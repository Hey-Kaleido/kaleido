import AppKit
import Carbon.HIToolbox

/// Watches the right ⌥ key alone. Other apps' keys are only visible with Accessibility access, and none is stored.
@MainActor
public final class RightOptionKey {
    nonisolated(unsafe) private var monitors: [Any] = []
    private var isDown = false

    /// Reports the key going down and up, and any key typed with it.
    public init(down: @escaping () -> Void, up: @escaping () -> Void, typed: @escaping () -> Void) {
        let watch: (NSEvent) -> Void = { [weak self] event in
            guard let self else { return }
            if event.type == .keyDown {
                if isDown { typed() }
                return
            }
            let isAlone = event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .option
            if Int(event.keyCode) == kVK_RightOption, isAlone, !isDown {
                isDown = true
                down()
            } else if isDown, !isAlone {
                isDown = false
                up()
            }
        }
        let kinds: NSEvent.EventTypeMask = [.flagsChanged, .keyDown]
        let others = NSEvent.addGlobalMonitorForEvents(matching: kinds) { event in MainActor.assumeIsolated { watch(event) } }
        let own = NSEvent.addLocalMonitorForEvents(matching: kinds) { event in
            MainActor.assumeIsolated { watch(event) }
            return event
        }
        monitors = [others, own].compactMap(\.self)
    }

    deinit { monitors.forEach(NSEvent.removeMonitor) }
}
