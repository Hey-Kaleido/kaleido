import AppKit
import CoreAudio
import KaleidoPorts

/// Volume per app through Core Audio process taps. Needs the permission to record the sound of the system.
public final class SystemSoundMixer: SoundMixer {
    private struct Source {
        let app: SoundingApp
        var processes: [AudioObjectID]
    }

    private var taps: [String: AppTap] = [:]
    private var volumes: [String: Float] = [:]
    /// Sound arrived once, so the user has allowed it.
    private var isProven = false
    nonisolated private static let patience = Duration.seconds(20)

    /// Creates the adapter; nothing is tapped until a volume changes.
    public init() {}

    /// Apps making sound now, by name.
    public var apps: [SoundingApp] {
        sources(onlyPlaying: true).map(\.app).sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }

    /// Every place where sound can come out.
    public var outputs: [SoundOutput] {
        devices.compactMap { device in
            guard let id = device.text(kAudioDevicePropertyDeviceUID), let name = device.text(kAudioObjectPropertyName) else { return nil }
            return SoundOutput(id: id, name: name)
        }
    }

    /// The one the system uses.
    public var output: String? { AudioObject.system.objects(kAudioHardwarePropertyDefaultOutputDevice).first?.text(kAudioDevicePropertyDeviceUID) }

    /// Changes the output of the whole system.
    public func use(output: String) throws {
        guard let device = devices.first(where: { $0.text(kAudioDevicePropertyDeviceUID) == output }),
            AudioObject.system.set(kAudioHardwarePropertyDefaultOutputDevice, to: device)
        else { throw MixerError.failed }
        refresh()
    }

    /// Changes the volume of one app; 1 leaves it as it was.
    public func set(volume: Double, for app: String) async throws {
        guard volume < 1 else {
            (volumes[app], taps[app]) = (nil, nil)
            return
        }
        volumes[app] = Float(volume)
        do {
            try await prove(app)
            try follow(app, sources(onlyPlaying: false))
        } catch {
            (volumes[app], taps[app]) = (nil, nil)
            throw error
        }
    }

    /// Follows apps that started or stopped, and changes of output.
    public func refresh() {
        guard isProven, !volumes.isEmpty else { return }
        let sources = sources(onlyPlaying: false)
        for app in volumes.keys { try? follow(app, sources) }
    }

    /// Covers every process of the app, on the output in use. An app that closed keeps its volume for when it returns.
    private func follow(_ app: String, _ sources: [Source]) throws {
        guard let volume = volumes[app], let output, let processes = sources.first(where: { $0.app.id == app })?.processes else { return }
        if let tap = taps[app], tap.processes == processes, tap.output == output {
            tap.dial.volume = volume
            return
        }
        taps[app] = nil
        taps[app] = try AppTap(processes: processes, output: output, volume: volume, mode: .replace)
    }

    /// Without permission the sound arrives empty, and replacing it would silence the app. So it is only listened to first.
    private func prove(_ app: String) async throws {
        guard !isProven else { return }
        guard let output, let processes = sources(onlyPlaying: false).first(where: { $0.app.id == app })?.processes else {
            throw MixerError.nothingHeard
        }
        guard try await Self.hears(processes, on: output) else { throw MixerError.nothingHeard }
        isProven = true
    }

    /// Core Audio waits here while macOS asks the user, so this never runs on the main thread.
    @concurrent private static func hears(_ processes: [AudioObjectID], on output: String) async throws -> Bool {
        let probe = try AppTap(processes: processes, output: output, volume: 0, mode: .listen)
        let start = ContinuousClock.now
        while !probe.dial.hasHeard {
            guard start.duration(to: .now) < patience else { return false }
            try await Task.sleep(for: .milliseconds(100))
        }
        return true
    }

    private var devices: [AudioObject] {
        AudioObject.system.objects(kAudioHardwarePropertyDevices).filter { device in
            device.hasOutput && device.text(kAudioDevicePropertyDeviceUID)?.hasPrefix(AppTap.prefix) == false
        }
    }

    /// Browsers and others play from helpers, so each process is counted for the app the user sees.
    private func sources(onlyPlaying: Bool) -> [Source] {
        let open = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy != .prohibited && $0.bundleIdentifier != nil }
        var found: [String: Source] = [:]
        for process in AudioObject.system.objects(kAudioHardwarePropertyProcessObjectList) {
            guard let pid = process.number(kAudioProcessPropertyPID).map(pid_t.init(bitPattern:)), pid != getpid(),
                !onlyPlaying || process.number(kAudioProcessPropertyIsRunningOutput) == 1,
                let app = Self.owner(of: pid, bundle: process.text(kAudioProcessPropertyBundleID) ?? "", among: open), let id = app.bundleIdentifier
            else { continue }
            let sounding = SoundingApp(id: id, name: app.localizedName ?? id, url: app.bundleURL)
            found[id, default: Source(app: sounding, processes: [])].processes.append(process.id)
        }
        return found.values.map { Source(app: $0.app, processes: $0.processes.sorted()) }
    }

    private static func owner(of pid: pid_t, bundle: String, among open: [NSRunningApplication]) -> NSRunningApplication? {
        var current = pid
        for _ in 0..<6 where current > 1 {
            if let app = open.first(where: { $0.processIdentifier == current && $0.activationPolicy == .regular }) { return app }
            current = parent(of: current)
        }
        // The system starts the helpers of web pages, so they have no parent app.
        let owner = bundle.hasPrefix("com.apple.WebKit") ? "com.apple.Safari" : bundle
        return open.filter { app in app.bundleIdentifier.map { owner == $0 || owner.hasPrefix($0 + ".") } ?? false }
            .max { ($0.bundleIdentifier?.count ?? 0) < ($1.bundleIdentifier?.count ?? 0) }
    }

    private static func parent(of pid: pid_t) -> pid_t {
        var info = proc_bsdinfo()
        let size = Int32(MemoryLayout<proc_bsdinfo>.size)
        return proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, size) == size ? pid_t(info.pbi_ppid) : 0
    }
}
