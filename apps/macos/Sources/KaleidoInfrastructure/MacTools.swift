import AppKit
import IOKit.ps
import KaleidoCore
import KaleidoPorts

/// System requests on macOS, with public interfaces only. User text always travels as an argument, never as code.
public struct MacTools: SystemTools {
    private static let mostFiles = 6

    /// Creates the adapter; nothing runs until asked.
    public init() {}

    /// Runs one request.
    public func run(_ tool: SystemTool) async throws -> ToolOutcome {
        switch tool {
        case .openApp(let name, let role):
            let apps = try MacApps.find(name, role: role)
            guard apps.count == 1 else { return .choices(apps) }
            try await open(at: apps[0].url)
        case .quitApp(let name, let role): if try await !MacApps.running(name, role: role).terminate() { throw ToolError.failed }
        case .openSite(let address): try open("https://" + address)
        case .search(.files, let query): return .files(try await files(named: query))
        case .search(let place, let query): try open(address(of: place, query))
        case .setVolume(let percent): try await script("set volume output volume \(percent) without output muted")
        case .changeVolume(let points): try await script("set volume output volume ((output volume of (get volume settings)) + (\(points)))")
        case .mute(let on): try await script("set volume \(on ? "with" : "without") output muted")
        case .muteMicrophone(let on): try SoundDevices.setMicrophone(muted: on)
        case .setAppearance(let look):
            try await script("tell application \"System Events\" to tell appearance preferences to set dark mode to \(look == .dark)")
        case .sleepDisplay: try await Self.launch("/usr/bin/pmset", ["displaysleepnow"])
        case .screenshot: try await open(at: URL(filePath: "/System/Applications/Utilities/Screenshot.app"))
        case .readScreen: return try await ScreenReader.read()
        case .pickColor: return await ScreenReader.pickColor()
        // The app keeps the recorder, because a recording outlives the request.
        case .recordScreen: throw ToolError.unsupported
        case .runShortcut(let name): try await runShortcut(name)
        case .createNote(let text): try await createNote(text)
        case .draftMail(let text): try open("mailto:?body=" + Self.escaped(text))
        case .battery: return battery()
        case .storage: return try storage()
        case .setWifi(let on): try MacControls.setWiFi(on)
        // macOS has no public way to switch Bluetooth, so its settings open instead.
        case .openBluetooth: try open("x-apple.systempreferences:com.apple.BluetoothSettings")
        case .load: return try await SystemLoad.measure()
        }
        return .done
    }

    // MARK: Apps and links

    private func open(at app: URL) async throws {
        do { _ = try await NSWorkspace.shared.openApplication(at: app, configuration: .init()) } catch { throw ToolError.failed }
    }

    private func open(_ address: String) throws {
        guard let url = URL(string: address), NSWorkspace.shared.open(url) else { throw ToolError.failed }
    }

    private func address(of place: SearchPlace, _ query: String) -> String {
        switch place {
        case .maps: "maps://?q=" + Self.escaped(query)
        case .youTube: "https://www.youtube.com/results?search_query=" + Self.escaped(query)
        case .web, .files: "https://www.google.com/search?q=" + Self.escaped(query)
        }
    }

    // MARK: Files, notes and shortcuts

    private func files(named query: String) async throws -> [URL] {
        let found = try await Self.launch("/usr/bin/mdfind", ["-onlyin", NSHomeDirectory(), "-name", query])
        let library = NSHomeDirectory() + "/Library/"
        return found.split(separator: "\n").lazy.map(String.init).filter { !$0.hasPrefix(library) && !$0.contains("/node_modules/") }.prefix(
            Self.mostFiles
        )
        .map { URL(filePath: $0) }
    }

    private func createNote(_ text: String) async throws {
        let html = text.replacing("&", with: "&amp;").replacing("<", with: "&lt;").replacing(">", with: "&gt;")
        try await script(
            "on run argv", "tell application \"Notes\" to make new note with properties {body:item 1 of argv}", "end run", arguments: [html])
    }

    private func runShortcut(_ name: String) async throws {
        let names = try await Self.launch("/usr/bin/shortcuts", ["list"]).split(separator: "\n").map(String.init)
        guard let shortcut = Self.best(name, in: names, names: { [$0] }) else { throw ToolError.notFound(name) }
        try await Self.launch("/usr/bin/shortcuts", ["run", shortcut])
    }

    // MARK: Status

    private func battery() -> ToolOutcome {
        let info = IOPSCopyPowerSourcesInfo().takeRetainedValue()
        let sources = IOPSCopyPowerSourcesList(info).takeRetainedValue() as [CFTypeRef]
        for source in sources {
            guard let details = IOPSGetPowerSourceDescription(info, source)?.takeUnretainedValue() as? [String: Any],
                details[kIOPSTypeKey] as? String == kIOPSInternalBatteryType, let percent = details[kIOPSCurrentCapacityKey] as? Int
            else { continue }
            return .battery(percent: percent, isCharging: details[kIOPSIsChargingKey] as? Bool ?? false)
        }
        return .noBattery
    }

    private func storage() throws -> ToolOutcome {
        let keys: Set<URLResourceKey> = [.volumeAvailableCapacityForImportantUsageKey, .volumeTotalCapacityKey]
        let values = try URL(filePath: NSHomeDirectory()).resourceValues(forKeys: keys)
        guard let free = values.volumeAvailableCapacityForImportantUsage, let total = values.volumeTotalCapacity else { throw ToolError.failed }
        return .storage(free: free, total: Int64(total))
    }

    // MARK: Helpers

    /// The item whose name equals, starts with or contains the words, in that order.
    static func best<Item>(_ wanted: String, in items: [Item], names: (Item) -> [String]) -> Item? {
        let wanted = fold(wanted)
        guard !wanted.isEmpty else { return nil }
        let tests: [(String) -> Bool] = [{ $0 == wanted }, { $0.hasPrefix(wanted) }, { wanted.count > 2 && $0.contains(wanted) }]
        for test in tests { if let item = items.first(where: { names($0).contains { test(fold($0)) } }) { return item } }
        return nil
    }

    private static func fold(_ text: String) -> String {
        text.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil).filter { !$0.isWhitespace }
    }

    static func escaped(_ text: String) -> String {
        text.addingPercentEncoding(withAllowedCharacters: .alphanumerics.intersection(.init(charactersIn: "\0"..."~"))) ?? ""
    }

    private func script(_ lines: String..., arguments: [String] = []) async throws {
        do { try await OSAScript.run(lines.flatMap { ["-e", $0] } + arguments) } catch PlayerError.notAllowed { throw ToolError.notAllowed } catch {
            throw ToolError.failed
        }
    }

    @concurrent
    @discardableResult
    private static func launch(_ path: String, _ arguments: [String]) async throws -> String {
        let process = Process(), output = Pipe()
        process.executableURL = URL(filePath: path)
        process.arguments = arguments
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard process.terminationStatus == 0 else { throw ToolError.failed }
        return String(decoding: data, as: UTF8.self)
    }
}
