import CoreAudio
import Foundation
import KaleidoPorts
import Synchronization

/// Values shared with the audio thread, without locks.
final class TapDial: Sendable {
    private let level: Atomic<UInt32>
    private let heard = Atomic(false)

    /// Starts at a volume from 0 to 1.
    init(level: Float) { self.level = Atomic(level.bitPattern) }

    /// Volume from 0 to 1.
    var volume: Float {
        get { Float(bitPattern: level.load(ordering: .relaxed)) }
        set { level.store(newValue.bitPattern, ordering: .relaxed) }
    }

    /// Whether any sound has arrived.
    var hasHeard: Bool { heard.load(ordering: .relaxed) }

    /// Notes that sound arrived.
    func hear() { heard.store(true, ordering: .relaxed) }
}

/// Takes the sound of one app and plays it again at another volume. Nothing is kept.
final class AppTap {
    /// What the tap does with the sound.
    enum Mode {
        /// Only checks that sound arrives; the app is heard as always.
        case listen
        /// Replaces the sound of the app.
        case replace
    }

    /// Begins the identifier of every device made here.
    static let prefix = "com.heykaleido.tap."
    /// Processes it covers.
    let processes: [AudioObjectID]
    /// Output it plays through.
    let output: String
    /// Volume, and whether sound arrived.
    let dial: TapDial
    private var tap = AudioObjectID(kAudioObjectUnknown)
    private var device = AudioObjectID(kAudioObjectUnknown)
    private var callback: AudioDeviceIOProcID?

    /// Starts at once.
    init(processes: [AudioObjectID], output: String, volume: Float, mode: Mode) throws {
        self.processes = processes
        self.output = output
        dial = TapDial(level: volume)
        do { try start(mode) } catch {
            stop()
            throw error
        }
    }

    deinit { stop() }

    private func start(_ mode: Mode) throws {
        let description = CATapDescription(stereoMixdownOfProcesses: processes)
        description.name = "Kaleido"
        description.isPrivate = true
        // The app sounds by itself again if Kaleido stops reading.
        description.muteBehavior = mode == .replace ? .mutedWhenTapped : .unmuted
        guard AudioHardwareCreateProcessTap(description, &tap) == noErr else { throw MixerError.failed }
        let parts: [String: Any] = [
            kAudioAggregateDeviceNameKey: "Kaleido", kAudioAggregateDeviceUIDKey: Self.prefix + UUID().uuidString,
            kAudioAggregateDeviceMainSubDeviceKey: output, kAudioAggregateDeviceIsPrivateKey: true, kAudioAggregateDeviceIsStackedKey: false,
            kAudioAggregateDeviceTapAutoStartKey: true, kAudioAggregateDeviceSubDeviceListKey: [[kAudioSubDeviceUIDKey: output]],
            kAudioAggregateDeviceTapListKey: [[kAudioSubTapUIDKey: description.uuid.uuidString, kAudioSubTapDriftCompensationKey: true]],
        ]
        guard AudioHardwareCreateAggregateDevice(parts as CFDictionary, &device) == noErr else { throw MixerError.failed }
        guard AudioDeviceCreateIOProcIDWithBlock(&callback, device, nil, Self.player(dial, isSilent: mode == .listen)) == noErr,
            AudioDeviceStart(device, callback) == noErr
        else { throw MixerError.failed }
    }

    private func stop() {
        if let callback {
            AudioDeviceStop(device, callback)
            AudioDeviceDestroyIOProcID(device, callback)
        }
        if device != kAudioObjectUnknown { AudioHardwareDestroyAggregateDevice(device) }
        if tap != kAudioObjectUnknown { AudioHardwareDestroyProcessTap(tap) }
        (callback, device, tap) = (nil, AudioObjectID(kAudioObjectUnknown), AudioObjectID(kAudioObjectUnknown))
    }

    private static func player(_ dial: TapDial, isSilent: Bool) -> AudioDeviceIOBlock {
        // Only the audio thread touches this value.
        nonisolated(unsafe) var level = dial.volume
        return { _, input, _, output, _ in
            let inputs = UnsafeMutableAudioBufferListPointer(UnsafeMutablePointer(mutating: input))
            let outputs = UnsafeMutableAudioBufferListPointer(output)
            // The microphone of a headset comes first; the tap is always last.
            guard let source = inputs.last else { return }
            let target = isSilent ? 0 : dial.volume
            if mix(source, into: outputs, from: level, to: target) { dial.hear() }
            level = target
        }
    }

    /// Copies stereo sound into every buffer, moving smoothly between two volumes. Returns whether there was any sound.
    @discardableResult
    static func mix(_ source: AudioBuffer, into outputs: UnsafeMutableAudioBufferListPointer, from: Float, to: Float) -> Bool {
        let channels = Int(source.mNumberChannels)
        guard channels > 0, let samples = source.mData?.assumingMemoryBound(to: Float.self) else { return false }
        let frames = Int(source.mDataByteSize) / MemoryLayout<Float>.size / channels
        let total = outputs.reduce(0) { $0 + Int($1.mNumberChannels) }
        var hasSound = false, first = 0
        for frame in 0..<frames where samples[frame * channels] != 0 || samples[frame * channels + channels - 1] != 0 {
            hasSound = true
            break
        }
        for buffer in outputs {
            let width = Int(buffer.mNumberChannels)
            defer { first += width }
            guard width > 0, let target = buffer.mData?.assumingMemoryBound(to: Float.self) else { continue }
            let room = Int(buffer.mDataByteSize) / MemoryLayout<Float>.size / width
            for frame in 0..<room {
                let isInside = frame < frames
                let left = isInside ? samples[frame * channels] : 0, right = isInside ? samples[frame * channels + channels - 1] : 0
                let level = from + (to - from) * Float(frame + 1) / Float(room)
                for channel in 0..<width {
                    let value: Float =
                        switch first + channel {
                        case 0: total == 1 ? (left + right) / 2 : left
                        case 1: right
                        default: 0
                        }
                    target[frame * width + channel] = value * level
                }
            }
        }
        return hasSound
    }
}
