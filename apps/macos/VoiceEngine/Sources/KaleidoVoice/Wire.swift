import Foundation

/// One line of JSON that `kaleido-voice` writes to this program.
struct Request: Decodable, Sendable {
    /// Programs that can read a voice.
    enum Engine: String, Decodable, Sendable {
        case qwen3
        case voxcpm2
    }

    let engine: Engine
    /// Where the files of the model are.
    let folder: String
    let text: String
    /// Two letters.
    let language: String
    let voice: String
    /// How the speaker sounds, in English.
    let style: String
    /// What a designed speaker says once, to be recognized afterwards.
    let sample: String
}

/// The way back: a count of samples and the samples, or a count that means it failed. Everything is little endian.
struct Wire: Sendable {
    private static let failure = UInt32.max
    private let output: FileHandle

    /// Keeps the real output and sends what libraries print to the error stream.
    init() {
        output = FileHandle(fileDescriptor: dup(STDOUT_FILENO))
        dup2(STDERR_FILENO, STDOUT_FILENO)
    }

    /// Sends the sound of one request.
    func send(_ samples: [Float]) throws {
        try send(count: UInt32(samples.count))
        try samples.withUnsafeBytes { try output.write(contentsOf: Data($0)) }
    }

    /// Says that a request gave no sound.
    func fail() throws { try send(count: Self.failure) }

    private func send(count: UInt32) throws {
        try withUnsafeBytes(of: count.littleEndian) { try output.write(contentsOf: Data($0)) }
    }
}
