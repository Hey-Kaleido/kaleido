#if DEBUG
    import AppKit
    import KaleidoInfrastructure

    /// Replaces this copy with the version another address serves: `Kaleido --rehearse-update <server> <log>`.
    enum UpdateRehearsal {
        /// Returns false when the flag is absent.
        static func runIfRequested() -> Bool {
            let arguments = ProcessInfo.processInfo.arguments
            guard let flag = arguments.firstIndex(of: "--rehearse-update"), arguments.indices.contains(flag + 2) else { return false }
            let updater = BundleUpdater(server: arguments[flag + 1])
            Task {
                var result = "nothing newer than \(updater.version)"
                do {
                    if let update = try await updater.check() {
                        try await updater.install { _ in }
                        result = "\(updater.version) became \(update.version)"
                    }
                } catch { result = "failed: \(error)" }
                try? result.write(toFile: arguments[flag + 2], atomically: true, encoding: .utf8)
                NSApp.terminate(nil)
            }
            return true
        }
    }
#endif
