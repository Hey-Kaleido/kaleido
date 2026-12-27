import AppKit
import CoreAudio
import EventKit
import KaleidoCore
import KaleidoPorts
import SwiftUI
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

/// The same app whatever the words and the language of this Mac.
@Test(arguments: ["calendario", "Calendar", "calendar"]) func theCalendarOpensInAnyLanguage(name: String) throws {
    let found = try MacApps.find(name, role: .calendar)
    #expect(found.count == 1 && found.first?.url.pathExtension == "app")
}

@Test func kindsOfAppsAreFoundAndInventedNamesAreNot() throws {
    for role in [AppRole.browser, .terminal, .music, .notes, .files, .systemSettings] {
        #expect(try MacApps.find("an unlikely name", role: role).count == 1, "\(role)")
    }
    #expect(throws: ToolError.notFound("an unlikely name")) { try MacApps.find("an unlikely name", role: nil) }
}

@Test func secretsAreNoticedButNotRead() {
    let board = NSPasteboard(name: .init("com.heykaleido.tests.\(UUID().uuidString)"))
    defer { board.releaseGlobally() }
    board.clearContents()
    board.setString("before", forType: .string)
    let watcher = PasteboardWatcher(board: board)
    #expect(watcher.next() == nil)
    board.clearContents()
    board.setString("hunter2", forType: .string)
    board.setString("", forType: .init("org.nspasteboard.ConcealedType"))
    #expect(watcher.next() == CopiedText(text: "", isSecret: true))
    watcher.copy("plain")
    #expect(watcher.next() == CopiedText(text: "plain", isSecret: false) && watcher.next() == nil)
}

@Test func repetitionsBecomeCalendarRules() {
    let rules = [Repeat.daily, .days(days: Data([1, 3, 7])), .weekly, .monthly].map(EventKitAgenda.rule)
    #expect(rules.map(\.frequency) == [.daily, .weekly, .weekly, .monthly] && rules.allSatisfy { $0.interval == 1 && $0.recurrenceEnd == nil })
    #expect(rules[1].daysOfTheWeek?.map(\.dayOfTheWeek) == [.monday, .wednesday, .sunday])
}

@Test func theLoadIsMeasured() async throws {
    guard case .load(let processor, let graphics, let used, let total) = try await MacTools().run(.load) else { return #expect(Bool(false)) }
    #expect((0...1).contains(processor) && (0...1).contains(graphics ?? 0) && used > 0 && used < total)
}

@Test func aVoiceExistsForTheUsersLanguage() { #expect(!SystemVoiceOutput().voices.isEmpty) }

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

@Test func textAndCodesAreReadFromAnImage() async throws {
    let view = VStack(spacing: 30) {
        Text(verbatim: "Room 204 at noon").font(.system(size: 40, weight: .bold))
        Text(verbatim: "Bring the blue folder").font(.system(size: 40))
    }
    let renderer = ImageRenderer(content: view.padding(60).background(.white).foregroundStyle(.black))
    renderer.scale = 2
    let image = try #require(renderer.cgImage)
    #expect(try await ScreenReader.text(in: image) == "Room 204 at noon\nBring the blue folder")
}

@Test func colorsAreWrittenForTheWeb() { #expect(ScreenReader.hex(red: 1, green: 0.3569, blue: -0.2) == "#FF5B00") }

@Test func recordingsFitTheEncoder() {
    #expect(SystemScreenRecorder.fitted(CGSize(width: 1501, height: 801), scale: 2) == CGSize(width: 3002, height: 1602))
    let wide = SystemScreenRecorder.fitted(CGSize(width: 3440, height: 1440), scale: 2)
    #expect(wide.width == 4096 && wide.height == 1714)
}

@Test func aTapKeepsEachSideAndFollowsTheVolume() {
    var input: [Float] = [1, -1, 1, -1], stereo = [Float](repeating: 9, count: 4), mono = [Float](repeating: 9, count: 2)
    func play(_ input: inout [Float], into output: inout [Float], channels: UInt32, from: Float, to: Float) -> Bool {
        let size = UInt32(MemoryLayout<Float>.size)
        return input.withUnsafeMutableBytes { source in
            output.withUnsafeMutableBytes { target in
                var list = AudioBufferList(
                    mNumberBuffers: 1,
                    mBuffers: AudioBuffer(mNumberChannels: channels, mDataByteSize: UInt32(target.count), mData: target.baseAddress))
                #expect(target.count % Int(size * channels) == 0)
                return withUnsafeMutablePointer(to: &list) {
                    AppTap.mix(
                        AudioBuffer(mNumberChannels: 2, mDataByteSize: UInt32(source.count), mData: source.baseAddress),
                        into: UnsafeMutableAudioBufferListPointer($0), from: from, to: to)
                }
            }
        }
    }
    #expect(play(&input, into: &stereo, channels: 2, from: 0, to: 1))
    #expect(stereo == [0.5, -0.5, 1, -1])
    #expect(play(&input, into: &mono, channels: 1, from: 1, to: 1))
    #expect(mono == [0, 0])
    var silence = [Float](repeating: 0, count: 4)
    #expect(!play(&silence, into: &stereo, channels: 2, from: 1, to: 1))
}

@Test func aChosenLanguageGoesFirstAndKeepsTheOthers() {
    #expect(AppLanguagePreference.order(["es-MX", "en-MX"], first: "en") == ["en-MX", "es-MX"])
    #expect(AppLanguagePreference.order(["zh-Hans-MX", "en-MX"], first: "zh-Hans") == ["zh-Hans-MX", "en-MX"])
    #expect(AppLanguagePreference.order(["es-MX", "en-MX"], first: "pt") == ["pt", "es-MX", "en-MX"])
}

@Test func onlyTheSameSignerCanReplaceAnApp() throws {
    let calculator = URL(filePath: "/System/Applications/Calculator.app"), notes = URL(filePath: "/System/Applications/Notes.app")
    let signer = try #require(AppSignature(of: calculator))
    #expect(signer.signed(calculator))
    #expect(!signer.signed(notes))
    #expect(!signer.signed(URL(filePath: "/System/Applications/Missing.app")))
}

@Test func downloadsOfOtherAppsAreFollowed() async throws {
    let folder = FileManager.default.temporaryDirectory.resolvingSymlinksInPath().appending(path: "kaleido-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "report.pdf.crdownload")
    try Data().write(to: file)
    let source = PublishedDownloads(folder: folder)
    source.isOn = true
    defer { source.isOn = false }
    let progress = Progress(parent: nil, userInfo: [.fileOperationKindKey: Progress.FileOperationKind.downloading, .fileURLKey: file])
    (progress.kind, progress.totalUnitCount, progress.completedUnitCount) = (.file, 100, 25)
    progress.publish()
    for _ in 0..<200 where source.read().first?.name != "report.pdf" { try await Task.sleep(for: .milliseconds(20)) }
    let item = try #require(source.read().first)
    #expect(item.name == "report.pdf" && item.fraction == 0.25)
    progress.unpublish()
    for _ in 0..<200 where !source.read().isEmpty { try await Task.sleep(for: .milliseconds(20)) }
    #expect(source.read().isEmpty)
}
