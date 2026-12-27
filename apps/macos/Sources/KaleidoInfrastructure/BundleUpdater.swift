import AppKit
import KaleidoCore
import KaleidoPorts
import Security
import Synchronization

/// Updates the app from its public releases. A version is accepted only with the signature of the running one.
@MainActor
public final class BundleUpdater: AppUpdater {
    #if arch(arm64)
        private static let file = "Kaleido-macos-arm64.dmg"
    #else
        private static let file = "Kaleido-macos-x86_64.dmg"
    #endif
    private let app: URL
    private let releases: Releases
    private var found: Release?
    /// The version that is running.
    public let version: String

    /// `server` replaces the public releases, to try an update before it is published.
    public init(bundle: Bundle = .main, server: String? = nil) {
        app = bundle.bundleURL
        version = bundle.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""
        releases = Releases(server: server)
    }

    /// Asks for the newest version.
    public func check() async throws -> AppUpdate? {
        do { found = try await releases.newer(current: version, file: Self.file) } catch { throw Self.explain(error) }
        return found.map { AppUpdate(version: $0.version, notes: URL(string: $0.notes), size: Int64($0.size)) }
    }

    /// Downloads the version found last and replaces the app with it.
    public func install(progress: @escaping @MainActor (Double) -> Void) async throws {
        guard let found else { return }
        guard let signer = AppSignature.ofRunningApp() else { throw AppUpdateError.ownBuild }
        let files = FileManager.default
        // macOS runs a quarantined app from a read-only copy until the user moves it.
        guard !app.path.contains("/AppTranslocation/"), files.isWritableFile(atPath: app.deletingLastPathComponent().path) else {
            throw AppUpdateError.notMovable
        }
        guard let folder = try? files.url(for: .itemReplacementDirectory, in: .userDomainMask, appropriateFor: app, create: true) else {
            throw AppUpdateError.noRoom
        }
        defer { try? files.removeItem(at: folder) }
        let image = folder.appending(path: "Kaleido.dmg"), relay = ProgressRelay(progress)
        do {
            try await withTaskCancellationHandler {
                try await releases.download(release: found, place: image.path, listener: relay)
            } onCancel: {
                relay.cancel()
            }
        } catch { throw Self.explain(error) }
        let fresh = try await Self.unpack(image, in: folder)
        guard await Self.isRight(fresh, version: found.version, signer: signer) else { throw AppUpdateError.damaged }
        guard !Task.isCancelled else { throw AppUpdateError.cancelled }
        do { _ = try files.replaceItemAt(app, withItemAt: fresh, options: .usingNewMetadataOnly) } catch { throw AppUpdateError.notAllowed }
    }

    /// Leaves a helper that opens the app once this one has quit.
    public func relaunch() throws {
        let helper = Process()
        helper.executableURL = URL(filePath: "/bin/sh")
        helper.arguments = [
            "-c", #"while /bin/kill -0 "$0" 2>/dev/null; do /bin/sleep 0.2; done; exec /usr/bin/open "$1""#,
            String(ProcessInfo.processInfo.processIdentifier), app.path,
        ]
        try helper.run()
        NSApp.terminate(nil)
    }

    /// Copies the app out of a disk image.
    @concurrent
    private static func unpack(_ image: URL, in folder: URL) async throws -> URL {
        let volume = folder.appending(path: "image"), fresh = folder.appending(path: "Kaleido.app")
        guard run("/usr/bin/hdiutil", "attach", "-quiet", "-nobrowse", "-noautoopen", "-readonly", "-mountpoint", volume.path, image.path) else {
            throw AppUpdateError.damaged
        }
        defer { _ = run("/usr/bin/hdiutil", "detach", "-quiet", "-force", volume.path) }
        guard run("/usr/bin/ditto", volume.appending(path: "Kaleido.app").path, fresh.path) else { throw AppUpdateError.noRoom }
        return fresh
    }

    @concurrent
    private static func isRight(_ app: URL, version: String, signer: AppSignature) async -> Bool {
        let plist = NSDictionary(contentsOf: app.appending(path: "Contents/Info.plist"))
        return plist?["CFBundleShortVersionString"] as? String == version && signer.signed(app)
    }

    nonisolated private static func run(_ path: String, _ arguments: String...) -> Bool {
        let process = Process()
        process.executableURL = URL(filePath: path)
        process.arguments = arguments
        (process.standardOutput, process.standardError) = (FileHandle.nullDevice, FileHandle.nullDevice)
        guard (try? process.run()) != nil else { return false }
        process.waitUntilExit()
        return process.terminationStatus == 0
    }

    private static func explain(_ error: any Error) -> AppUpdateError {
        switch error as? UpdateFailure {
        case .Busy: .busy
        case .Damaged: .damaged
        case .NoRoom: .noRoom
        case .Cancelled: .cancelled
        case .Unreachable, nil: .unreachable
        }
    }
}

/// Who signed an app, and as which app.
struct AppSignature: @unchecked Sendable {
    /// Immutable, so it can be shared.
    private let requirement: SecRequirement

    /// The signer of the app that is running. Nil when nobody signed it.
    static func ofRunningApp() -> AppSignature? {
        var running: SecCode?
        guard SecCodeCopySelf([], &running) == errSecSuccess, let running else { return nil }
        var code: SecStaticCode?
        guard SecCodeCopyStaticCode(running, [], &code) == errSecSuccess, let code else { return nil }
        return AppSignature(code)
    }

    /// The signer of an app on disk. Nil when nobody signed it.
    init?(of app: URL) {
        var code: SecStaticCode?
        guard SecStaticCodeCreateWithPath(app as CFURL, [], &code) == errSecSuccess, let code else { return nil }
        self.init(code)
    }

    private init?(_ code: SecStaticCode) {
        var details: CFDictionary?, requirement: SecRequirement?
        guard SecCodeCopySigningInformation(code, SecCSFlags(rawValue: kSecCSSigningInformation), &details) == errSecSuccess,
            // An ad hoc signature has no certificates and only matches that exact copy.
            let certificates = (details as? [String: Any])?[kSecCodeInfoCertificates as String] as? [Any], !certificates.isEmpty,
            SecCodeCopyDesignatedRequirement(code, [], &requirement) == errSecSuccess, let requirement
        else { return nil }
        self.requirement = requirement
    }

    /// Whether the same person signed `app` as the same app, and nothing in it changed since.
    func signed(_ app: URL) -> Bool {
        var code: SecStaticCode?
        guard SecStaticCodeCreateWithPath(app as CFURL, [], &code) == errSecSuccess, let code else { return false }
        let everything = SecCSFlags(rawValue: kSecCSCheckAllArchitectures | kSecCSCheckNestedCode | kSecCSStrictValidate)
        return SecStaticCodeCheckValidity(code, everything, requirement) == errSecSuccess
    }
}

/// Carries progress to the main thread and a cancellation to the download.
private final class ProgressRelay: UpdateDownloadListener {
    private let isCancelled = Mutex(false)
    private let progress: @MainActor (Double) -> Void

    init(_ progress: @escaping @MainActor (Double) -> Void) { self.progress = progress }

    func cancel() { isCancelled.withLock { $0 = true } }

    func updateProgress(fraction: Double) -> Bool {
        Task { @MainActor [progress] in progress(fraction) }
        return !isCancelled.withLock { $0 }
    }
}
