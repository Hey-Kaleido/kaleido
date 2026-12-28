import Foundation
import KaleidoCore
import Observation

/// The chat of the user's Twitch channel. It is read only while someone can see it.
@Observable
final class ChatModel {
    /// Reads the chat of a channel until the result is dropped.
    typealias Reader = (String, any ChatListener) async throws -> AnyObject

    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let read: Reader
    @ObservationIgnored private let connection = Connection(pause: 15)
    @ObservationIgnored private var chat: AnyObject?
    /// Brings the island into view when the chat opens.
    @ObservationIgnored var onOpen: () -> Void = {}
    /// Last messages, oldest first.
    private(set) var messages: [ChatMessage] = []
    /// Whether the chat is on screen. A stream opens it and closes it again.
    private(set) var isOpen = false

    /// Connects only while open.
    init(core: KaleidoCore, presence: PresenceModel, read: @escaping Reader) {
        (self.core, self.presence, self.read) = (core, presence, read)
    }

    /// State of the connection.
    var link: Connection.State { connection.state }

    /// Channel of the user; empty when there is none. Text that cannot be a channel is not kept.
    var channel: String { presence.settings.chatChannel }

    /// Keeps a channel written as a name or a link. Returns false when it cannot be one.
    func use(channel text: String) -> Bool {
        let name = text.trimmingCharacters(in: .whitespaces).isEmpty ? "" : chatChannel(text: text)
        guard let name else { return false }
        if name != channel {
            presence.settings.chatChannel = name
            leave()
            sync()
            connect()
        }
        return true
    }

    /// Shows or hides the chat. Returns what is missing, if anything.
    func show(_ on: Bool) -> String? {
        let isDone = core.showChat(on: on)
        sync()
        guard isDone else { return String(localized: "Write your Twitch channel in Settings, Connections.") }
        if on { retry() }
        return nil
    }

    /// Joins again now.
    func retry() {
        connection.retry()
        connect()
    }

    /// Opens with the stream and reconnects by itself. Call about once per second.
    func tick(isLive: Bool) {
        core.followStream(isLive: isLive)
        sync()
        connect()
    }

    private func sync() {
        let next = core.isChatOpen()
        guard next != isOpen else { return }
        isOpen = next
        if next { onOpen() } else { leave() }
    }

    private func connect() {
        guard isOpen, connection.isDue, let attempt = connection.begin() else { return }
        let name = channel, relay = ChatRelay(model: self, attempt: attempt)
        Task {
            do {
                let made = try await read(name, relay)
                if connection.opened(attempt) { chat = made }
            } catch { connection.failed(attempt, Self.explain(error, name)) }
        }
    }

    private func leave() {
        connection.leave()
        (chat, messages) = (nil, [])
    }

    fileprivate func received(_ next: [ChatMessage], from attempt: UInt64) { if connection.takes(attempt) { messages = next } }

    fileprivate func closed(_ attempt: UInt64) { if connection.closed(attempt) { chat = nil } }

    private static func explain(_ error: any Error, _ channel: String) -> String {
        if case ChatFailure.NoChannel = error { return String(localized: "Twitch has no channel named \(channel).") }
        return String(localized: "Twitch did not answer.")
    }
}

/// Brings the chat to the main thread, in order.
private final class ChatRelay: ChatListener {
    private let news: AsyncStream<[ChatMessage]?>.Continuation

    @MainActor init(model: ChatModel, attempt: UInt64) {
        let (stream, news) = AsyncStream.makeStream(of: [ChatMessage]?.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await messages in stream { if let messages { model?.received(messages, from: attempt) } else { model?.closed(attempt) } }
        }
    }

    deinit { news.finish() }

    nonisolated func chatChanged(messages: [ChatMessage]) { news.yield(messages) }
    nonisolated func chatLinkClosed() {
        news.yield(nil)
        news.finish()
    }
}
