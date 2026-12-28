import Foundation

/// Speaks with the large voices, which need the graphics of Apple silicon.
///
/// It runs apart from the app so its memory comes back when it ends, and it ends when its input closes. It never uses the network.
@main
struct KaleidoVoice {
    static func main() async throws {
        let wire = Wire(), speaker = await Speaker()
        while let line = readLine() {
            do {
                try await wire.send(speaker.say(JSONDecoder().decode(Request.self, from: Data(line.utf8))))
            } catch {
                FileHandle.standardError.write(Data("\(error)\n".utf8))
                try wire.fail()
            }
        }
    }
}
