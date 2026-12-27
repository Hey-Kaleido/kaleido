import Carbon.HIToolbox

/// A shortcut that works from anywhere. Carbon hotkeys need no permission.
@MainActor
public final class GlobalHotkey {
    /// Shortcuts Kaleido uses. Letters go with ⌃⌥⌘.
    public enum Key: UInt32, Sendable {
        /// Opens the island.
        case k = 1
        /// Keeps the Mac awake, or lets it sleep.
        case a = 2
        /// Turns the microphone off for every app, or on again.
        case m = 6

        /// Escape alone.
        case escape = 3
        /// Escape while the talk shortcut is held.
        case escapeWithShortcut = 4
        /// Escape while ⌥ is held.
        case escapeWithOption = 5

        fileprivate var code: UInt32 {
            switch self {
            case .k: UInt32(kVK_ANSI_K)
            case .a: UInt32(kVK_ANSI_A)
            case .m: UInt32(kVK_ANSI_M)
            case .escape, .escapeWithShortcut, .escapeWithOption: UInt32(kVK_Escape)
            }
        }

        fileprivate var modifiers: UInt32 {
            switch self {
            case .k, .a, .m, .escapeWithShortcut: UInt32(controlKey | optionKey | cmdKey)
            case .escape: 0
            case .escapeWithOption: UInt32(optionKey)
            }
        }
    }

    private static var actions: [UInt32: (down: () -> Void, up: () -> Void)] = [:]
    private static var listens = false
    private let key: Key
    nonisolated(unsafe) private var reference: EventHotKeyRef?

    /// Registers the shortcut until this object goes away.
    public init(_ key: Key, down: @escaping () -> Void, up: @escaping () -> Void = {}) {
        self.key = key
        Self.actions[key.rawValue] = (down, up)
        Self.listen()
        let id = EventHotKeyID(signature: 0x4B4C_4431, id: key.rawValue)
        RegisterEventHotKey(key.code, key.modifiers, id, GetApplicationEventTarget(), 0, &reference)
    }

    deinit { if let reference { UnregisterEventHotKey(reference) } }

    private static func listen() {
        guard !listens else { return }
        listens = true
        let events = [kEventHotKeyPressed, kEventHotKeyReleased].map {
            EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32($0))
        }
        InstallEventHandler(
            GetApplicationEventTarget(),
            { _, event, _ in
                var id = EventHotKeyID()
                GetEventParameter(
                    event, EventParamName(kEventParamDirectObject), EventParamType(typeEventHotKeyID), nil, MemoryLayout<EventHotKeyID>.size, nil, &id
                )
                let pressed = id.id
                let isDown = GetEventKind(event) == UInt32(kEventHotKeyPressed)
                MainActor.assumeIsolated {
                    let action = GlobalHotkey.actions[pressed]
                    isDown ? action?.down() : action?.up()
                }
                return noErr
            }, events.count, events, nil, nil)
    }
}
