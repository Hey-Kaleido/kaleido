import KaleidoCore
import KaleidoPorts
import Observation

/// What the user copied lately. Lives in memory and only if the user wants it.
@Observable
final class ClipsModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let source: any ClipboardSource
    /// Newest first.
    private(set) var items: [Clip] = []

    /// Follows `source` while the setting is on.
    init(core: KaleidoCore, presence: PresenceModel, source: any ClipboardSource) {
        self.core = core
        self.presence = presence
        self.source = source
    }

    /// Whether copied texts are remembered. Turning it off forgets them.
    var isOn: Bool {
        get { presence.settings.keepsClips }
        set {
            // What was copied before saying yes is not looked at.
            source.skip()
            presence.settings.keepsClips = newValue
            items = core.clips()
        }
    }

    /// Looks for something new. Call about once per second.
    func tick() {
        guard isOn, let copied = source.next() else { return }
        core.recordClip(text: copied.text, isSecret: copied.isSecret)
        items = core.clips()
    }

    /// Copies a text again.
    func copy(_ clip: Clip) { source.copy(clip.text) }

    /// Forgets one text.
    func forget(_ clip: Clip) {
        core.forgetClip(id: clip.id)
        items = core.clips()
    }

    /// Forgets everything.
    func clear() {
        core.clearClips()
        items = []
    }
}
