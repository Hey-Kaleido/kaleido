import Foundation
import KaleidoCore
import Observation

/// The chat of the user's Twitch channel. It is read only while someone can see it.
@Observable
final class ChatModel {
    /// Reads the chat of a channel until the result is dropped.
    typealias Reader = (String, any ChatListener) async throws -> AnyObject

    /// State of the connection.
    enum Link: Equatable {
        /// Not connected.
        case off
        /// Joining.
        case connecting
        /// Reading.
        case on
        /// What went wrong.
        case failed(String)
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let read: Reader
    @ObservationIgnored private var chat: AnyObject?
    @ObservationIgnored private var generation = 0
    @ObservationIgnored private var nextTry = Date.distantPast
    @ObservationIgnored private var wasLive = false
    @ObservationIgnored private var cameWithStream = false
    /// Last messages, oldest first.
    private(set) var messages: [ChatMessage] = []
    /// State of the connection.
    private(set) var link = Link.off
    /// Whether the chat is on screen. A stream opens it and closes it again.
    private(set) var isOpen = false
    private static let pause: TimeInterval = 15

    /// Connects only while open.
    init(presence: PresenceModel, read: @escaping Reader) {
        self.presence = presence
        self.read = read
    }

    /// Channel of the user; empty when there is none. Text that cannot be a channel is not kept.
    var channel: String { presence.settings.chatChannel }

    /// Keeps a channel written as a name or a link. Returns false when it cannot be one.
    func use(channel text: String) -> Bool {
        let name = text.trimmingCharacters(in: .whitespaces).isEmpty ? "" : chatChannel(text: text)
        guard let name else { return false }
        if name != channel {
            presence.settings.chatChannel = name
            leave()
            if name.isEmpty { isOpen = false }
        }
        return true
    }

    /// Shows or hides the chat. Returns what is missing, if anything.
    func show(_ on: Bool) -> String? {
        cameWithStream = false
        guard on else {
            isOpen = false
            leave()
            return nil
        }
        guard !channel.isEmpty else { return String(localized: "Write your Twitch channel in Settings, Recording.") }
        isOpen = true
        retry()
        return nil
    }

    /// Joins again now.
    func retry() {
        if link != .on, link != .connecting { link = .off }
        nextTry = .distantPast
        connect()
    }

    /// Opens with the stream and reconnects by itself. Call about once per second.
    func tick(isLive: Bool) {
        if isLive != wasLive {
            wasLive = isLive
            if isLive, !isOpen, !channel.isEmpty { (isOpen, cameWithStream) = (true, true) }
            if !isLive, cameWithStream { _ = show(false) }
        }
        connect()
    }

    private func connect() {
        guard isOpen, link == .off, .now >= nextTry else { return }
        nextTry = .now + Self.pause
        generation += 1
        link = .connecting
        let current = generation, name = channel, relay = ChatRelay(model: self, generation: current)
        Task {
            do {
                let made = try await read(name, relay)
                guard current == generation else { return }
                (chat, link) = (made, .on)
            } catch {
                guard current == generation else { return }
                link = .failed(Self.explain(error, name))
            }
        }
    }

    private func leave() {
        generation += 1
        (chat, link, messages) = (nil, .off, [])
        nextTry = .distantPast
    }

    fileprivate func received(_ next: [ChatMessage], from generation: Int) { if generation == self.generation { messages = next } }

    fileprivate func closed(_ generation: Int) {
        guard generation == self.generation else { return }
        // It may close before `connect` learns that it opened.
        self.generation += 1
        (chat, link) = (nil, .off)
        nextTry = .now + Self.pause
    }

    private static func explain(_ error: any Error, _ channel: String) -> String {
        if case ChatFailure.NoChannel = error { return String(localized: "Twitch has no channel named \(channel).") }
        return String(localized: "Twitch did not answer.")
    }
}

/// Brings the chat to the main thread, in order.
private final class ChatRelay: ChatListener {
    private let news: AsyncStream<[ChatMessage]?>.Continuation

    @MainActor init(model: ChatModel, generation: Int) {
        let (stream, news) = AsyncStream.makeStream(of: [ChatMessage]?.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await messages in stream { if let messages { model?.received(messages, from: generation) } else { model?.closed(generation) } }
        }
    }

    deinit { news.finish() }

    nonisolated func chatChanged(messages: [ChatMessage]) { news.yield(messages) }
    nonisolated func chatLinkClosed() {
        news.yield(nil)
        news.finish()
    }
}
