import KaleidoCore
import KaleidoPorts
import Observation

/// Quick controls of the Mac. They are read only while someone looks at them.
@Observable
final class ControlsModel {
    @ObservationIgnored private let controls: any SystemControls
    @ObservationIgnored private let tools: any SystemTools
    /// How the switches are now.
    private(set) var state = ControlState()
    /// What went wrong, if anything.
    private(set) var problem: String?
    /// Whether they are on screen.
    @ObservationIgnored var isVisible = false {
        didSet {
            problem = nil
            refresh()
        }
    }

    /// Reads nothing until visible.
    init(controls: any SystemControls, tools: any SystemTools) {
        self.controls = controls
        self.tools = tools
    }

    /// Follows changes made elsewhere. Call about once per second.
    func tick() { if isVisible { refresh() } }

    /// Changes the volume, from 0 to 1. Moving it also ends the silence.
    func set(volume: Double) async {
        do { try controls.set(volume: volume) } catch { problem = String(localized: "These speakers have their own volume control.") }
        state.volume = volume
        if state.isMuted, volume > 0 { await run(.mute(on: false)) }
    }

    /// Carries out a request and reads the switches again.
    func run(_ tool: SystemTool) async {
        do {
            _ = try await SystemPrompt.during { try await tools.run(tool) }
            problem = nil
        } catch ToolError.notAllowed {
            problem = String(localized: "Allow it in System Settings, Privacy & Security, Automation.")
        } catch {
            problem = String(localized: "macOS could not do that.")
        }
        refresh()
    }

    /// Turns the microphone off for every app, or on again, and tells how it ended.
    func toggleMicrophone() async -> Feedback {
        guard let wasMuted = controls.read().isMicrophoneMuted else {
            return Feedback(text: String(localized: "This microphone cannot be muted from here."), isProblem: true)
        }
        await run(.muteMicrophone(on: !wasMuted))
        if let problem { return Feedback(text: problem, isProblem: true) }
        return Feedback(text: wasMuted ? String(localized: "Your microphone is on.") : String(localized: "Your microphone is off."))
    }

    private func refresh() {
        guard isVisible else { return }
        let next = controls.read()
        if next != state { state = next }
    }
}
