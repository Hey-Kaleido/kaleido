import AppKit
import IOKit.pwr_mgt
import KaleidoCore
import Synchronization

/// macOS side of the Rust core: power, idle time, running apps and storage.
public final class MacHost: SystemHost {
    private static let settingsKey = "settings.v1"
    private static let journalKey = "journal.v1"
    private let assertion = Mutex<IOPMAssertionID?>(nil)
    // UserDefaults is documented as thread-safe but not marked Sendable.
    nonisolated(unsafe) private let defaults: UserDefaults

    /// Creates the adapter; it holds nothing until asked. Saves in `defaults`.
    public init(defaults: UserDefaults = .standard) { self.defaults = defaults }

    /// Takes a power assertion, visible in `pmset -g assertions`.
    public func holdAwake(keepDisplayAwake: Bool) {
        releaseAwake()
        let type = keepDisplayAwake ? kIOPMAssertPreventUserIdleDisplaySleep : kIOPMAssertPreventUserIdleSystemSleep
        var id = IOPMAssertionID(0)
        let status = IOPMAssertionCreateWithName(type as CFString, IOPMAssertionLevel(kIOPMAssertionLevelOn), "Kaleido" as CFString, &id)
        let created = status == kIOReturnSuccess ? id : nil
        assertion.withLock { $0 = created }
    }

    /// Drops the power assertion.
    public func releaseAwake() {
        assertion.withLock { held in
            if let id = held { IOPMAssertionRelease(id) }
            held = nil
        }
    }

    /// Whether Accessibility access is granted.
    public static var isPresenceTrusted: Bool { AXIsProcessTrusted() }

    /// Whether simulated input is allowed.
    public func presenceAuthorized() -> Bool { Self.isPresenceTrusted }

    /// Time since the last real or simulated input.
    public func secondsSinceInput() -> Double {
        guard let any = CGEventType(rawValue: ~0) else { return 0 }
        return CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: any)
    }

    /// Moves the pointer one pixel and back; chat apps count it as activity.
    public func nudge() {
        guard let origin = CGEvent(source: nil)?.location else { return }
        for dx in [1.0, 0.0] {
            CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: CGPoint(x: origin.x + dx, y: origin.y), mouseButton: .left)?
                .post(tap: .cghidEventTap)
        }
    }

    /// Bundle identifiers of open apps.
    public func runningAppIds() -> [String] {
        NSWorkspace.shared.runningApplications.compactMap(\.bundleIdentifier)
    }

    /// Reads the saved JSON.
    public func loadSettings() -> String? { defaults.string(forKey: Self.settingsKey) }

    /// Stores the JSON in user defaults.
    public func saveSettings(json: String) { defaults.set(json, forKey: Self.settingsKey) }

    /// Reads what got done, as JSON.
    public func loadJournal() -> String? { defaults.string(forKey: Self.journalKey) }

    /// Stores what got done in user defaults.
    public func saveJournal(json: String) { defaults.set(json, forKey: Self.journalKey) }

    /// Shows the system prompt for Accessibility access.
    public static func requestPresenceAccess() {
        _ = AXIsProcessTrustedWithOptions(["AXTrustedCheckOptionPrompt": true] as CFDictionary)
    }
}
