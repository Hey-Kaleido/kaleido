import FoundationModels
import KaleidoCore
import KaleidoPorts

import struct KaleidoCore.Prompt

/// Reasons and answers with the model that comes with Apple Intelligence. Nothing leaves this Mac.
public final class AppleReasoner: Reasoner {
    /// Longer than this and the literal reading is a better answer.
    private static let patience = Duration.seconds(12)
    /// An answer has nothing to fall back on, so it may take longer.
    private static let answerPatience = Duration.seconds(60)

    // The usual filter refuses harmless slang, and here the model can only pick from a list.
    private let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
    // Free answers keep the usual filter.
    private let writer = SystemLanguageModel.default

    /// Loads nothing until it is needed.
    public init() {}

    /// False on Intel, with Apple Intelligence off or while its model downloads.
    public var isReady: Bool { model.isAvailable }

    /// Loads the model, so the first request does not wait for it.
    public func prepare() {
        if isReady { LanguageModelSession(model: model).prewarm() }
    }

    /// Fills in a form in a session of its own, so requests never mix.
    public func fill(form: Questionnaire) async -> [String]? {
        try? await Self.wait(atMost: Self.patience) { try await self.answers(to: form) }
    }

    /// Answers in a session that knows only the instructions and turns of the prompt.
    public func write(prompt: Prompt) async throws -> String {
        guard writer.isAvailable else { throw BrainFailure.NotReady }
        do {
            return try await Self.wait(atMost: Self.answerPatience) {
                let session = LanguageModelSession(model: self.writer, transcript: Self.transcript(of: prompt))
                return try await session.respond(to: prompt.question).content
            }
        } catch { throw Self.failure(error) }
    }

    /// Gives up when the time is over, and stops the work.
    private static func wait<Value: Sendable>(atMost limit: Duration, for work: @escaping @Sendable () async throws -> Value) async throws -> Value {
        try await withThrowingTaskGroup(of: Value.self) { group in
            group.addTask { try await work() }
            group.addTask {
                try await Task.sleep(for: limit)
                throw BrainFailure.Declined
            }
            defer { group.cancelAll() }
            guard let first = try await group.next() else { throw BrainFailure.Declined }
            return first
        }
    }

    private static func transcript(of prompt: Prompt) -> Transcript {
        func text(_ content: String) -> [Transcript.Segment] { [.text(Transcript.TextSegment(content: content))] }
        let turns = prompt.turns.flatMap { turn -> [Transcript.Entry] in
            [
                .prompt(Transcript.Prompt(segments: text(turn.question))),
                .response(Transcript.Response(assetIDs: [], segments: text(turn.answer))),
            ]
        }
        return Transcript(entries: [.instructions(Transcript.Instructions(segments: text(prompt.instructions), toolDefinitions: []))] + turns)
    }

    private static func failure(_ error: any Error) -> BrainFailure {
        if let failure = error as? BrainFailure { return failure }
        if #available(macOS 27, *), let failure = error as? LanguageModelError {
            return switch failure {
            case .contextSizeExceeded: .TooLong
            case .guardrailViolation, .refusal, .timeout: .Declined
            default: .Failed(detail: failure.localizedDescription)
            }
        }
        return switch error as? LanguageModelSession.GenerationError {
        case .exceededContextWindowSize: .TooLong
        case .guardrailViolation, .refusal: .Declined
        case .assetsUnavailable: .NotReady
        default: .Failed(detail: error.localizedDescription)
        }
    }

    private func answers(to form: Questionnaire) async throws -> [String] {
        let fields = form.fields.map { DynamicGenerationSchema.Property(name: $0.name, description: $0.about, schema: Self.schema(of: $0)) }
        let schema = try GenerationSchema(root: DynamicGenerationSchema(name: "Form", properties: fields), dependencies: [])
        let session = LanguageModelSession(model: model, instructions: form.instructions)
        let content = try await session.respond(to: form.question, schema: schema, options: GenerationOptions(sampling: .greedy)).content
        return try form.fields.map { field in
            guard case .someOf = field.accepts else { return try content.value(String.self, forProperty: field.name) }
            return try content.value([String].self, forProperty: field.name).joined(separator: ",")
        }
    }

    private static func schema(of field: Field) -> DynamicGenerationSchema {
        switch field.accepts {
        case .words: DynamicGenerationSchema(type: String.self)
        case .oneOf(let options): DynamicGenerationSchema(name: "One of \(field.name)", anyOf: options)
        case .someOf(let options, let most):
            DynamicGenerationSchema(
                arrayOf: DynamicGenerationSchema(name: "Some of \(field.name)", anyOf: options), minimumElements: 1, maximumElements: Int(most))
        }
    }
}
