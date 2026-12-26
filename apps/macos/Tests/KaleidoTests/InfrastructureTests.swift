import Foundation
import KaleidoCore
import Testing

@testable import KaleidoInfrastructure

@Test func appleScriptDataIsDecodedStrictly() {
    #expect(ScriptedMusicPlayer.decodeAppleScriptData("«data tdta48656C6C6F»") == Data("Hello".utf8))
    #expect(ScriptedMusicPlayer.decodeAppleScriptData("«data tdta4»") == nil)
    #expect(ScriptedMusicPlayer.decodeAppleScriptData("missing value") == nil)
}

@Test func theKeychainKeepsReplacesAndErases() throws {
    let store = KeychainStore(service: "com.heykaleido.tests.\(UUID().uuidString)")
    defer { try? store.delete("host") }
    #expect(!store.contains("host"))
    try store.save("one", for: "host")
    try store.save("two", for: "host")
    #expect(try store.read("host") == "two")
    try store.delete("host")
    #expect(try store.read("host") == nil)
}

@Test func aQuestionCannotRunCommandsInTheTerminal() throws {
    let script = AgentFiles.launchScript(for: .claudeCode, asking: "it's $(touch /tmp/x) `id`; rm -rf \"~\"")
    let line = try #require(script.split(separator: "\n").last).replacing("exec claude --", with: "printf %s")
    let shell = Process(), pipe = Pipe()
    shell.executableURL = URL(filePath: "/bin/zsh")
    shell.arguments = ["-c", String(line)]
    shell.standardOutput = pipe
    try shell.run()
    shell.waitUntilExit()
    #expect(String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self) == "it's $(touch /tmp/x) `id`; rm -rf \"~\"")
}

@Test func namesMatchFromExactToPartial() {
    let names = ["Visual Studio Code", "Música", "Notas", "Notas de voz"]
    let find = { MacTools.best($0, in: names, names: { [$0] }) }
    #expect(find("notas") == "Notas" && find("musica") == "Música" && find("studio code") == "Visual Studio Code")
    #expect(find("x") == nil && find("") == nil)
}

@Test func searchTextCannotAddParameters() { #expect(MacTools.escaped("a&b=c #ñ") == "a%26b%3Dc%20%23%C3%B1") }

@Test func storageIsReadFromTheSystem() async throws {
    guard case .storage(let free, let total) = try await MacTools().run(.storage) else { return #expect(Bool(false)) }
    #expect(free > 0 && free <= total)
}

/// Text and confidence measured with real models: Spanish speech heard by both, and English speech heard by both.
@Test(arguments: [
    (("Recuerda me mañana las nueve pagar la Luz.", 0.74), ("Recuérdame mañana a las nueve pagar la luz.", 0.99), "es"),
    (("Every Spotify", 0.77), ("Abre Spotify", 0.99), "es"), (("", 0), ("Dame tres ideas para cenar rápido", 0.99), "es"),
    (("Remind me tomorrow at nine to pay the bill.", 0.86), ("Remind me tomorrow at 9 to pay the bill", 0.87), "en"),
    (("What is the capital of France?", 0.97), ("What is the capital of Friends?", 0.9), "en"),
])
func theSpokenLanguageWins(english: (String, Double), spanish: (String, Double), spoken: String) {
    for order in [["en", "es"], ["es", "en"]] {
        var hearing = Hearing(languages: order)
        if !english.0.isEmpty { hearing.hear(english.0, in: "en", isFinal: true, confidence: english.1) }
        hearing.hear(spanish.0, in: "es", isFinal: true, confidence: spanish.1)
        #expect(hearing.best == (spoken == "es" ? spanish.0 : english.0))
    }
}

@Test func wordsStillBeingHeardAreShown() {
    var hearing = Hearing(languages: ["en", "es"])
    #expect(hearing.best.isEmpty)
    hearing.hear("Recuer me mañana", in: "en", isFinal: false)
    hearing.hear("Recuérdame mañana", in: "es", isFinal: false)
    #expect(!hearing.best.isEmpty)
}
