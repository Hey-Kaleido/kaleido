import Foundation
import KaleidoCore
import KaleidoInfrastructure
import Testing

/// Loose requests answered by the real model of this Mac. Slow, and its result changes with the system, so it only runs on demand:
/// `KALEIDO_EXAM=1 swift test --package-path apps/macos --filter reasoningExam`
@Test(.enabled(if: ProcessInfo.processInfo.environment["KALEIDO_EXAM"] != nil && AppleReasoner().isReady))
func reasoningExam() async throws {
    let file = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "Exam/requests.txt")
    let core = KaleidoCore(host: QuietHost()), reasoner = AppleReasoner(), clock = ContinuousClock()
    var right = 0, all = 0, time = Duration.zero
    for line in try String(contentsOf: file, encoding: .utf8).split(separator: "\n") where !line.hasPrefix("#") {
        let parts = line.components(separatedBy: " => "), start = clock.now
        let verdict = await core.reason(request: parts[0], model: reasoner)
        let took = clock.now - start
        let steps: [Step]? =
            switch verdict {
            case .act(let steps), .doubt(let steps): steps
            case .answer, nil: nil
            }
        let got = steps?.map { kind($0.command) } ?? [verdict == nil ? "failed" : "answer"]
        let wanted = parts[1].components(separatedBy: " + ").map { $0.components(separatedBy: "/") }
        let isRight = got.count == wanted.count && zip(got, wanted).allSatisfy { $1.contains($0) }
        right += isRight ? 1 : 0
        all += 1
        time += took
        var isDoubt = false
        if case .doubt = verdict { isDoubt = true }
        let read = steps?.map { "\($0.command)" }.joined(separator: " + ") ?? got[0]
        print(isRight ? "ok " : "BAD", isDoubt ? "?" : " ", parts[0], "=>", read, isRight ? "" : "WANTED \(parts[1])", took)
    }
    print("EXAM \(right)/\(all), \(time / all) each")
    #expect(Double(right) / Double(all) >= 0.8)
}

private func kind(_ command: Command) -> String {
    func name(_ value: Any) -> String { Mirror(reflecting: value).children.first?.label ?? "\(value)" }
    if case .system(let tool) = command { return "system.\(name(tool))" }
    return name(command)
}
