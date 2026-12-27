import FoundationModels
import KaleidoCore
import KaleidoPorts

/// Reasons with the model that comes with Apple Intelligence. Nothing leaves this Mac.
public final class AppleReasoner: Reasoner {
    /// Longer than this and the literal reading is a better answer.
    private static let patience = Duration.seconds(12)

    // The usual filter refuses harmless slang, and here the model can only pick from a list.
    private let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)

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
        await withTaskGroup(of: [String]?.self) { group in
            group.addTask { try? await self.answers(to: form) }
            group.addTask {
                try? await Task.sleep(for: Self.patience)
                return nil
            }
            defer { group.cancelAll() }
            return await group.next() ?? nil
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
