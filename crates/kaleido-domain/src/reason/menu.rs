//! What a small model chooses from. Each entry is named by its result, because such a model follows names more than explanations.

/// One result a request may want.
pub(super) struct Way {
    pub(super) id: &'static str,
    pub(super) purpose: &'static str,
    /// What the model must read. Moments, amounts and apps with a fixed list are read here instead.
    pub(super) params: &'static [Param],
}

pub(super) struct Param {
    pub(super) name: &'static str,
    pub(super) about: &'static str,
    /// Empty when it takes the user's own words.
    pub(super) options: &'static [&'static str],
}

const fn way(id: &'static str, purpose: &'static str, params: &'static [Param]) -> Way {
    Way { id, purpose, params }
}

const fn words(name: &'static str, about: &'static str) -> Param {
    Param { name, about, options: &[] }
}

const fn choice(name: &'static str, options: &'static [&'static str]) -> Param {
    Param { name, about: "none said: use the first that fits", options }
}

pub(super) const MENU: &[Way] = &[
    way("play_music", "start music the user describes: a song, artist, style, mood or playlist", &[words("what", "the user's own words for the music, with its style or mood, or none")]),
    way("control_music", "act on the music that already sounds: stop it, skip it, repeat it, like it", &[choice("action", &["pause", "resume", "next", "previous", "shuffle", "in_order", "repeat", "play_once", "favorite"])]),
    way("name_song", "tell which song is sounding", &[]),
    way("lyrics", "show the words of the song", &[]),
    way("change_sound", "change how loud the computer is", &[choice("change", &["louder", "softer", "mute", "unmute", "exact"])]),
    way("app_sound", "change how loud one app is", &[words("app", "the user's own word for the app, or none"), choice("change", &["louder", "softer", "mute", "exact"])]),
    way("calendar_event", "put a meeting or an appointment in the calendar", &[words("title", "what it is about, in the user's own words, without the words that ask for it, or none")]),
    way("reminder", "remember to do something later", &[words("title", "only what must be done or kept in mind, in the user's own words, or none")]),
    way("write_note", "write something down to keep it", &[words("text", "the user's own words for the text, or none")]),
    way("show_day", "show today's meetings and pending things", &[]),
    way("start_timer", "count down minutes, or concentrate for a while", &[]),
    way("stop_timer", "cancel the countdown", &[]),
    way("open_app", "open an app, or a kind of app: calendar, browser, mail, music, notes, terminal, files, messages, maps, photos, settings", &[words("app", "the kind of app from the list, or the user's own word for the app")]),
    way("close_app", "close an app", &[words("app", "the user's own word for the app, or none")]),
    way("open_website", "open a website", &[words("address", "the address the user said, or none")]),
    way("search", "look for a page, a video, a place, or a file of the user", &[choice("place", &["web", "youtube", "maps", "files"]), words("query", "the user's own words for what to look for, or none")]),
    way("browser_tab", "act on the page or tab in front, or copy its link", &[choice("action", &["new", "private", "reload", "back", "forward", "close", "copy_link"])]),
    way("go_to_tab", "show a browser tab that is already open", &[words("name", "the user's own words for the name, or none")]),
    way("write_mail", "write a mail for the user to send", &[words("text", "the user's own words for the text, or none")]),
    way("keep_awake", "do not let the computer sleep", &[]),
    way("let_sleep", "let the computer sleep again", &[]),
    way("dark_or_light", "make windows dark or light, also when the light tires the eyes", &[choice("look", &["dark", "light"])]),
    way("screen_off", "turn only the screen off", &[]),
    way("screenshot", "take a picture of the screen", &[]),
    way("copy_from_screen", "copy text, a code or a color seen on the screen", &[choice("what", &["text", "color"])]),
    way("record_screen", "record a video of the screen", &[choice("state", &["start", "stop"])]),
    way("microphone", "turn the microphone on or off", &[choice("state", &["on", "off"])]),
    way("voice_call", "act on the Discord call", &[choice("action", &["mute", "unmute", "deafen", "undeafen", "leave"])]),
    way("stream", "act on OBS or a live stream", &[choice("action", &["record", "stop_recording", "go_live", "end_stream", "show_chat", "hide_chat"])]),
    way("wifi", "turn Wi-Fi on or off", &[choice("state", &["on", "off"])]),
    way("bluetooth", "open Bluetooth", &[]),
    way("weather", "tell the weather: rain, cold or heat", &[]),
    way("battery", "tell how much battery is left", &[]),
    way("disk_space", "tell how much disk space is left", &[]),
    way("computer_load", "tell how busy the processor and memory are", &[]),
    way("copied_before", "show what the user copied lately", &[]),
    way("widget", "show or hide a widget on the desktop", &[choice("kind", &["clock", "day", "music", "focus", "load", "week", "weather"]), choice("state", &["on", "off"])]),
    way("island_color", "change the color of Kaleido", &[choice("color", &["black", "graphite", "dusk", "ocean", "forest", "orchid"])]),
    way("run_shortcut", "run a Shortcut the user made", &[words("name", "the user's own words for the name, or none")]),
    way("count_numbers", "count out loud", &[]),
    way("answer", "explain, advise or chat, when the user asks about the world or just talks", &[]),
];

pub(super) fn find(id: &str) -> Option<&'static Way> {
    MENU.iter().find(|way| way.id == id)
}
