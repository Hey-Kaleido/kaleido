import CoreAudio
import KaleidoPorts

/// The microphone and the speakers in use, through Core Audio.
enum SoundDevices {
    /// Whether nothing would be heard now.
    static var isOutputMuted: Bool {
        guard let device = device(kAudioHardwarePropertyDefaultOutputDevice) else { return true }
        let isMuted: UInt32 = read(device, address(kAudioDevicePropertyMute, kAudioDevicePropertyScopeOutput)) ?? 0
        return isMuted != 0
    }

    /// Whether the default microphone is off; nil when it has no switch.
    static var isMicrophoneMuted: Bool? {
        guard let device = device(kAudioHardwarePropertyDefaultInputDevice) else { return nil }
        let isMuted: UInt32? = read(device, address(kAudioDevicePropertyMute, kAudioDevicePropertyScopeInput))
        return isMuted.map { $0 != 0 }
    }

    /// Turns the default microphone off for every app, or on again.
    static func setMicrophone(muted: Bool) throws {
        guard let device = device(kAudioHardwarePropertyDefaultInputDevice) else { throw ToolError.failed }
        var mute = address(kAudioDevicePropertyMute, kAudioDevicePropertyScopeInput), isSettable = DarwinBoolean(false)
        guard AudioObjectIsPropertySettable(device, &mute, &isSettable) == noErr, isSettable.boolValue else { throw ToolError.unsupported }
        var value: UInt32 = muted ? 1 : 0
        let size = UInt32(MemoryLayout<UInt32>.size)
        guard AudioObjectSetPropertyData(device, &mute, 0, nil, size, &value) == noErr else { throw ToolError.failed }
        // A device may accept the order and ignore it; never say it is off when it is not.
        guard isMicrophoneMuted == muted else { throw ToolError.failed }
    }

    private static func device(_ selector: AudioObjectPropertySelector) -> AudioObjectID? {
        let id: AudioObjectID? = read(AudioObjectID(kAudioObjectSystemObject), address(selector, kAudioObjectPropertyScopeGlobal))
        return id.flatMap { $0 == kAudioObjectUnknown ? nil : $0 }
    }

    private static func address(_ selector: AudioObjectPropertySelector, _ scope: AudioObjectPropertyScope) -> AudioObjectPropertyAddress {
        AudioObjectPropertyAddress(mSelector: selector, mScope: scope, mElement: kAudioObjectPropertyElementMain)
    }

    private static func read(_ object: AudioObjectID, _ address: AudioObjectPropertyAddress) -> UInt32? {
        var address = address, value: UInt32 = 0, size = UInt32(MemoryLayout<UInt32>.size)
        guard AudioObjectHasProperty(object, &address) else { return nil }
        return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &value) == noErr ? value : nil
    }
}
