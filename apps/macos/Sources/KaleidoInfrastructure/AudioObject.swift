import CoreAudio

/// Reads properties of Core Audio objects.
struct AudioObject {
    /// Identifier in Core Audio.
    let id: AudioObjectID
    /// The whole system.
    static let system = AudioObject(id: AudioObjectID(kAudioObjectSystemObject))

    /// A number.
    func number(_ selector: AudioObjectPropertySelector) -> UInt32? {
        var address = Self.address(selector), value: UInt32 = 0, size = UInt32(MemoryLayout<UInt32>.size)
        return AudioObjectGetPropertyData(id, &address, 0, nil, &size, &value) == noErr ? value : nil
    }

    /// A text.
    func text(_ selector: AudioObjectPropertySelector) -> String? {
        var address = Self.address(selector), value: Unmanaged<CFString>?, size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
        guard AudioObjectGetPropertyData(id, &address, 0, nil, &size, &value) == noErr else { return nil }
        return value?.takeRetainedValue() as String?
    }

    /// Other objects.
    func objects(_ selector: AudioObjectPropertySelector) -> [AudioObject] {
        var address = Self.address(selector), size: UInt32 = 0
        guard AudioObjectGetPropertyDataSize(id, &address, 0, nil, &size) == noErr, size > 0 else { return [] }
        var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
        guard AudioObjectGetPropertyData(id, &address, 0, nil, &size, &ids) == noErr else { return [] }
        return ids.prefix(Int(size) / MemoryLayout<AudioObjectID>.size).map(AudioObject.init)
    }

    /// Whether the device can play.
    var hasOutput: Bool {
        var address = Self.address(kAudioDevicePropertyStreams), size: UInt32 = 0
        address.mScope = kAudioDevicePropertyScopeOutput
        return AudioObjectGetPropertyDataSize(id, &address, 0, nil, &size) == noErr && size > 0
    }

    /// Changes which object a property refers to.
    func set(_ selector: AudioObjectPropertySelector, to object: AudioObject) -> Bool {
        var address = Self.address(selector), value = object.id
        return AudioObjectSetPropertyData(id, &address, 0, nil, UInt32(MemoryLayout<AudioObjectID>.size), &value) == noErr
    }

    private static func address(_ selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
        AudioObjectPropertyAddress(mSelector: selector, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    }
}
