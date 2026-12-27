import CoreWLAN
import Foundation
import KaleidoPorts

/// Switches of this Mac, with public interfaces only.
@MainActor
public final class MacControls: SystemControls {
    /// Creates the adapter; it reads only when asked.
    public init() {}

    /// How the switches are now.
    public func read() -> ControlState {
        ControlState(
            volume: SoundDevices.outputVolume, isMuted: SoundDevices.isOutputMuted, isMicrophoneMuted: SoundDevices.isMicrophoneMuted,
            isWiFiOn: CWWiFiClient.shared().interface()?.powerOn(), isDark: UserDefaults.standard.string(forKey: "AppleInterfaceStyle") == "Dark")
    }

    /// Changes the volume of the speakers.
    public func set(volume: Double) throws { try SoundDevices.setOutput(volume: volume) }

    /// Turns Wi-Fi on or off.
    nonisolated static func setWiFi(_ on: Bool) throws {
        guard let card = CWWiFiClient.shared().interface() else { throw ToolError.unsupported }
        do { try card.setPower(on) } catch { throw ToolError.failed }
    }
}
