import NaturalLanguage

/// What each language model heard. The one that makes most sense wins, so nobody has to choose a language.
struct Hearing {
    private struct Version {
        var settled = ""
        var draft = ""
        var confidence = 0.0
        var letters = 0.0
        var text: String { settled + draft }
    }

    /// Models report confidence only for settled text.
    private static let unsettled = 0.7
    private static let languageWeight = 0.25
    private var versions: [String: Version] = [:]
    private let languages: [String]

    /// `languages` are codes such as "es", the user's favorite first.
    init(languages: [String]) { self.languages = languages }

    /// Adds what one model heard. `confidence` goes from 0 to 1.
    mutating func hear(_ text: String, in language: String, isFinal: Bool, confidence: Double? = nil) {
        var version = versions[language] ?? Version()
        if isFinal {
            let count = Double(text.count)
            version.settled += text
            version.draft = ""
            version.confidence += (confidence ?? Self.unsettled) * count
            version.letters += count
        } else {
            version.draft = text
        }
        versions[language] = version
    }

    /// The version that makes most sense. Ties go to the favorite language.
    var best: String {
        let scored = languages.map { (text: versions[$0]?.text ?? "", score: score($0)) }
        return scored.reduce(("", -1.0)) { $1.score > $0.1 ? ($1.text, $1.score) : $0 }.0
    }

    private func score(_ language: String) -> Double {
        guard let version = versions[language], !version.text.isEmpty else { return -1 }
        let confidence = version.letters > 0 ? version.confidence / version.letters : Self.unsettled
        let recognizer = NLLanguageRecognizer()
        recognizer.processString(version.text)
        let likelihood = recognizer.languageHypotheses(withMaximum: 5).first { $0.key.rawValue.hasPrefix(language) }?.value ?? 0
        return confidence + Self.languageWeight * likelihood
    }
}
