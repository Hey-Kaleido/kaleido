//! Requests for the operating system, in both languages. Phrases must start the sentence.
use super::{Token, apps, calculator, contains_phrase, desktop, fold, panels, title_from, tokenize};
use crate::{AppRole, Appearance, CallAction, Command, SearchPlace, StudioAction, SystemTool};

pub(super) const VOLUME_STEP: i8 = 12;
const POLITE: &[&str] = &["oye", "hey", "kaleido", "please", "por", "favor", "puedes", "podrias", "can", "could", "you"];
const TRAILING: &[&str] = &["por", "favor", "please"];
const ARTICLES: &[&str] = &["el", "la", "los", "las", "the", "app", "aplicacion", "de", "of", "for", "to", "a"];

const HELP: &[&str] = &["que puedes hacer", "que sabes hacer", "ayuda", "what can you do", "help"];
const COPIED: &[&str] = &[
    "lo que copie", "lo copiado", "el texto copiado", "el portapapeles", "mi portapapeles", "what i copied", "the copied text", "the clipboard",
    "my clipboard",
];
const CLIPS: &[&str] = &[
    "historial del portapapeles", "historial de copias", "mis copias", "clipboard history", "my clips",
];
const COPIED_WHAT: &[&str] = &["que copie", "que he copiado", "what did i copy", "what have i copied"];
pub(super) const MICROPHONE: &[&str] = &["microfono", "micro", "mic", "microphone"];
const WIFI: &[&str] = &["wifi", "wi fi", "wi-fi"];
const TURN_ON: &[&str] = &["activa", "activame", "enciende", "prende", "unmute", "on", "abre"];
const TURN_OFF: &[&str] = &["silencia", "silenciame", "mutea", "muteame", "apaga", "desactiva", "mute", "off", "cierra"];
const LEAVE_CALL: &[&str] = &["sal de la llamada", "salte de la llamada", "deja la llamada", "cuelga", "cuelga la llamada", "leave the call", "leave call", "hang up"];
const UNDEAFEN: &[&str] = &["undeafen", "quita el ensordecer", "vuelve a oir"];
const DEAFEN: &[&str] = &["deafen", "ensordece", "ensordeceme"];
const LOAD: &[&str] = &["cpu", "ram", "procesador", "processor", "uso de memoria", "cuanta memoria", "memory usage", "how much memory"];
const LISTEN: &[&str] = &["escuchar algo", "escuchar musica", "oir algo", "oir musica", "listen to something", "listen to music", "listen to some music"];
const BATTERY: &[&str] = &["bateria", "battery"];
const STORAGE: &[&str] = &["espacio libre", "espacio me queda", "espacio queda", "espacio tengo", "free space", "space left", "storage left", "disk space"];
const DARK: &[&str] = &["modo oscuro", "dark mode"];
const LIGHT: &[&str] = &["modo claro", "light mode"];
const DISPLAY_OFF: &[&str] = &["apaga la pantalla", "apagar la pantalla", "turn off the screen", "turn off the display", "turn the screen off"];
const SCREENSHOT: &[&str] = &["captura de pantalla", "toma una captura", "haz una captura", "screenshot"];
pub(super) const UNMUTE: &[&str] = &["quita el silencio", "activa el sonido", "unmute", "sound on"];
pub(super) const MUTE: &[&str] = &["silencia", "silencio", "quita el sonido", "sin sonido", "mute"];
const RECORD: &[&str] = &[
    "graba", "grabar", "grabame", "empieza a grabar", "comienza a grabar", "inicia la grabacion", "record", "start recording", "start a recording",
];
const STOP_RECORDING: &[&str] = &[
    "deja de grabar", "para de grabar", "para la grabacion", "deten la grabacion", "termina la grabacion", "stop recording", "stop the recording",
    "end the recording", "finish the recording",
];
const SCREEN: &[&str] = &["pantalla", "screen", "display"];
const READ_SCREEN: &[&str] = &[
    "copia el texto de la pantalla", "copia el texto de una ventana", "copia el texto de la ventana", "lee la pantalla", "lee el qr", "lee el codigo qr",
    "escanea el qr", "copy the text on my screen", "copy the text on the screen", "copy the text from the screen", "copy the text in a window",
    "read the screen", "read my screen", "read the qr", "read the qr code", "scan the qr", "scan the qr code",
];
const PICK_COLOR: &[&str] = &[
    "elige un color", "copia un color", "toma un color", "que color es ese", "cuentagotas", "pick a color", "copy a color", "color picker",
    "what color is that",
];
const GO_LIVE: &[&str] = &[
    "empieza a transmitir", "comienza a transmitir", "inicia la transmision", "empieza el directo", "inicia el directo", "ponme en vivo", "go live",
    "start streaming", "start the stream", "start the live stream",
];
const END_STREAM: &[&str] = &[
    "deja de transmitir", "para de transmitir", "termina la transmision", "para la transmision", "deten la transmision", "termina el directo",
    "para el directo", "stop streaming", "stop the stream", "end the stream",
];
const LYRICS: &[&str] = &[
    "letra de la cancion", "letra de esta cancion", "la letra", "que dice la cancion", "que dice esta cancion", "lyrics", "the words of this song",
];
/// Words that mean every sound, not an app.
pub(super) const GENERIC_SOUND: &[&str] = &[
    "mac", "computadora", "compu", "ordenador", "equipo", "sistema", "sonido", "audio", "volumen", "todo", "bocinas", "altavoces", "computer", "laptop",
    "system", "sound", "volume", "everything", "speakers", "it", "this", "me", "musica", "music", "temporizador", "timer", "alarma", "alarm", "brillo",
    "brightness", "discord", "llamada", "call",
];
const VOLUME: &[&str] = &["volumen", "volume"];
pub(super) const UP: &[&str] = &["sube", "subir", "subele", "aumenta", "up", "raise", "louder", "increase"];
pub(super) const DOWN: &[&str] = &["baja", "bajar", "bajale", "reduce", "down", "lower", "quieter", "decrease"];

const SHORTCUT: &[&str] = &["ejecuta el atajo", "corre el atajo", "usa el atajo", "ejecuta atajo", "atajo", "run the shortcut", "run shortcut", "shortcut"];
const NOTE: &[&str] = &[
    "crea una nota", "haz una nota", "toma nota", "nueva nota", "anota", "apunta", "nota", "create a note", "make a note", "take a note", "new note",
    "write down", "note",
];
const MAIL: &[&str] = &["escribe un correo", "redacta un correo", "nuevo correo", "write an email", "draft an email", "new email"];
const ROUTE: &[&str] = &["como llego a", "como llegar a", "llevame a", "how do i get to", "directions to", "take me to"];
const FILES: &[&str] = &["busca el archivo", "busca archivo", "busca los archivos", "encuentra el archivo", "find the file", "find file", "search files for"];
pub(super) const SEARCH: &[&str] = &["busca", "buscar", "buscame", "googlea", "search for", "search", "look up", "google"];
pub(super) const OPEN: &[&str] = &["abre", "abrir", "abreme", "open", "launch"];
/// Softer ways to ask for a kind of app; an app's own name needs a clear "open".
pub(super) const WANT: &[&str] = &[
    "quiero ver", "quiero abrir", "quiero usar", "necesito ver", "necesito abrir", "necesito", "muestrame", "muestra", "ensename", "revisa", "ve a", "vamos a",
    "i want to see", "i want to open", "i want to use", "i need to see", "i need to open", "i need", "show me", "show", "check", "go to", "bring up",
    "pull up",
];
pub(super) const QUIT: &[&str] = &["cierra", "cerrar", "quit", "close"];
const PLACES: &[(&str, SearchPlace)] = &[
    ("youtube", SearchPlace::YouTube), ("mapas", SearchPlace::Maps), ("maps", SearchPlace::Maps), ("google", SearchPlace::Web),
    ("internet", SearchPlace::Web), ("la web", SearchPlace::Web), ("the web", SearchPlace::Web), ("mis archivos", SearchPlace::Files),
    ("my files", SearchPlace::Files),
];

/// Reads a request for the system; none when the sentence is about something else.
pub(super) fn interpret(input: &str) -> Option<Command> {
    if let Some(text) = calculator::answer(input) {
        return Some(Command::Show { text });
    }
    let mut tokens = tokenize(input);
    let start = tokens.iter().position(|token| !POLITE.contains(&token.norm.as_str()))?;
    tokens.drain(..start);
    let text = joined(&tokens);
    let has = |phrases: &[&str]| phrases.iter().any(|phrase| contains_phrase(&text, phrase));
    if HELP.contains(&text.as_str()) {
        return Some(Command::Help);
    }
    if let Some(command) = desktop::interpret(&tokens) {
        return Some(command);
    }
    if let Some(command) = panels::interpret(&tokens, input) {
        return Some(command);
    }
    if let Some(tool) = with_argument(&tokens) {
        return Some(Command::System { tool });
    }
    if has(CLIPS) || after(&tokens, COPIED_WHAT).is_some() {
        return Some(Command::ShowClips);
    }
    // Beyond this point phrases may sit anywhere, so longer sentences are left alone.
    if has(COPIED) {
        return Some(Command::AskAboutClipboard);
    }
    if tokens.len() > 8 || has(&["recuerdame", "remind me", "agenda", "schedule"]) {
        return None;
    }
    let says = |words: &[&str]| tokens.iter().any(|token| words.contains(&token.norm.as_str()));
    if let Some(action) = call(&has, &says) {
        return Some(Command::Call { action });
    }
    if let Some(action) = studio(&tokens, &has, &says) {
        return Some(Command::Studio { action });
    }
    // A search or an app named "lyrics" was read earlier; what is left is about the song.
    if has(LYRICS) {
        return Some(Command::ShowLyrics);
    }
    let tool = if has(STOP_RECORDING) {
        SystemTool::RecordScreen { on: false }
    } else if after(&tokens, RECORD).is_some_and(|rest| rest.is_empty()) || after(&tokens, RECORD).is_some() && says(SCREEN) {
        SystemTool::RecordScreen { on: true }
    } else if has(READ_SCREEN) {
        SystemTool::ReadScreen
    } else if has(PICK_COLOR) {
        SystemTool::PickColor
    } else if says(MICROPHONE) && says(TURN_OFF) {
        SystemTool::MuteMicrophone { on: true }
    } else if says(MICROPHONE) && says(TURN_ON) {
        SystemTool::MuteMicrophone { on: false }
    } else if has(WIFI) && (says(TURN_OFF) || says(TURN_ON)) {
        SystemTool::SetWifi { on: !says(TURN_OFF) }
    } else if says(&["bluetooth"]) && (says(TURN_OFF) || says(TURN_ON)) {
        SystemTool::OpenBluetooth
    } else if has(LISTEN) {
        open("music".into())
    } else if has(LOAD) {
        SystemTool::Load
    } else if has(VOLUME) {
        volume(&tokens)?
    } else if has(BATTERY) {
        SystemTool::Battery
    } else if has(STORAGE) {
        SystemTool::Storage
    } else if has(DARK) {
        SystemTool::SetAppearance { look: Appearance::Dark }
    } else if has(LIGHT) {
        SystemTool::SetAppearance { look: Appearance::Light }
    } else if has(DISPLAY_OFF) {
        SystemTool::SleepDisplay
    } else if has(SCREENSHOT) {
        SystemTool::Screenshot
    } else if has(UNMUTE) {
        SystemTool::Mute { on: false }
    } else if has(MUTE) {
        SystemTool::Mute { on: true }
    } else {
        return None;
    };
    Some(Command::System { tool })
}

fn with_argument(tokens: &[Token]) -> Option<SystemTool> {
    let plain = |rest: Vec<Token>| {
        let raw = rest.iter().map(|token| token.raw.as_str()).collect::<Vec<_>>().join(" ");
        (!raw.is_empty()).then_some(raw)
    };
    let titled = |rest: Vec<Token>, leading: &[&str]| Some(title_from(rest, leading, TRAILING)).filter(|title| !title.is_empty());
    if let Some(rest) = after(tokens, SHORTCUT) {
        return Some(SystemTool::RunShortcut { name: plain(trim(rest))? });
    }
    if let Some(rest) = after(tokens, NOTE) {
        return Some(SystemTool::CreateNote { text: titled(rest, &["que", "de", "con", "that", "about", "saying"])? });
    }
    if let Some(rest) = after(tokens, MAIL) {
        return Some(SystemTool::DraftMail { text: titled(rest, &["que", "diga", "diciendo", "saying", "that", "says"]).unwrap_or_default() });
    }
    if let Some(rest) = after(tokens, ROUTE) {
        return Some(SystemTool::Search { place: SearchPlace::Maps, query: plain(rest)? });
    }
    if let Some(rest) = after(tokens, FILES) {
        return Some(SystemTool::Search { place: SearchPlace::Files, query: plain(trim(rest))? });
    }
    if let Some(rest) = after(tokens, SEARCH) {
        let (place, rest) = place(rest);
        return Some(SystemTool::Search { place, query: plain(rest)? });
    }
    if let Some(rest) = after(tokens, OPEN) {
        let name = plain(trim(rest))?;
        // "Open the microphone" is about the microphone.
        if MICROPHONE.contains(&fold(&name).as_str()) {
            return None;
        }
        return Some(if is_site(&name) { SystemTool::OpenSite { address: name.to_lowercase() } } else { open(name) });
    }
    if let Some(name) = after(tokens, WANT).and_then(|rest| plain(trim(rest))).filter(|name| is_plain_role(name)) {
        return Some(open(name));
    }
    let name = after(tokens, QUIT).and_then(|rest| plain(trim(rest)))?;
    let is_microphone = tokens.iter().any(|token| MICROPHONE.contains(&token.norm.as_str()));
    (!is_microphone).then(|| SystemTool::QuitApp { role: apps::role(&name), name })
}

/// Opens an app by its name or by what it is for.
pub(crate) fn open(name: String) -> SystemTool {
    SystemTool::OpenApp { role: apps::role(&name), name }
}

/// The agenda has its own page on the island, so only a clear "open" leaves it.
fn is_plain_role(name: &str) -> bool {
    apps::role(name).is_some_and(|role| !matches!(role, AppRole::Calendar | AppRole::Reminders))
}

fn call(has: &dyn Fn(&[&str]) -> bool, says: &dyn Fn(&[&str]) -> bool) -> Option<CallAction> {
    if has(LEAVE_CALL) {
        return Some(CallAction::Leave);
    }
    if has(UNDEAFEN) {
        return Some(CallAction::Undeafen);
    }
    if has(DEAFEN) {
        return Some(CallAction::Deafen);
    }
    if !says(&["discord", "llamada", "call"]) {
        return None;
    }
    // "On Discord" also says "on", so turning off is read first.
    if says(TURN_OFF) { Some(CallAction::Mute) } else { says(TURN_ON).then_some(CallAction::Unmute) }
}

fn studio(tokens: &[Token], has: &dyn Fn(&[&str]) -> bool, says: &dyn Fn(&[&str]) -> bool) -> Option<StudioAction> {
    if has(END_STREAM) {
        return Some(StudioAction::StopStream);
    }
    if has(GO_LIVE) {
        return Some(StudioAction::StartStream);
    }
    if !says(&["obs"]) {
        return None;
    }
    if has(STOP_RECORDING) { Some(StudioAction::StopRecording) } else { after(tokens, RECORD).map(|_| StudioAction::StartRecording) }
}

/// What follows the first phrase that starts the sentence.
pub(super) fn after(tokens: &[Token], phrases: &[&str]) -> Option<Vec<Token>> {
    phrases.iter().find_map(|phrase| {
        let words = phrase.split(' ');
        let count = words.clone().count();
        let matches = tokens.len() >= count && words.zip(tokens).all(|(word, token)| word == token.norm);
        matches.then(|| tokens[count..].to_vec())
    })
}

pub(super) fn trim(tokens: Vec<Token>) -> Vec<Token> {
    let start = tokens.iter().position(|token| !ARTICLES.contains(&token.norm.as_str())).unwrap_or(tokens.len());
    let end = tokens.iter().rposition(|token| !TRAILING.contains(&token.norm.as_str())).map_or(start, |last| last + 1);
    tokens[start..end.max(start)].to_vec()
}

/// Takes "en YouTube" or "on YouTube" off either end.
fn place(mut tokens: Vec<Token>) -> (SearchPlace, Vec<Token>) {
    for (name, place) in PLACES {
        for link in ["en", "on", "in"] {
            let phrase = format!("{link} {name}");
            let count = phrase.split(' ').count();
            if let Some(rest) = after(&tokens, &[&phrase]) {
                return (*place, rest);
            }
            if tokens.len() > count && joined(&tokens[tokens.len() - count..]) == phrase {
                tokens.truncate(tokens.len() - count);
                return (*place, tokens);
            }
        }
    }
    (SearchPlace::Web, tokens)
}

fn volume(tokens: &[Token]) -> Option<SystemTool> {
    let says = |words: &[&str]| tokens.iter().any(|token| words.contains(&token.norm.as_str()));
    let level = tokens.iter().find_map(|token| token.norm.trim_end_matches('%').parse::<u32>().ok());
    match level {
        Some(level) => Some(SystemTool::SetVolume { percent: level.min(100) as u8 }),
        None if says(UP) => Some(SystemTool::ChangeVolume { points: VOLUME_STEP }),
        None if says(DOWN) => Some(SystemTool::ChangeVolume { points: -VOLUME_STEP }),
        None if says(&["maximo", "max", "maximum", "full"]) => Some(SystemTool::SetVolume { percent: 100 }),
        None => None,
    }
}

pub(crate) fn is_site(name: &str) -> bool {
    let host = name.split('/').next().unwrap_or_default();
    let is_safe = host.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-'));
    let ending = host.rsplit_once('.').map(|(_, ending)| ending);
    is_safe && !name.contains(' ') && ending.is_some_and(|ending| ending.len() >= 2 && ending != "app" && ending.chars().all(|c| c.is_ascii_alphabetic()))
}

pub(super) fn joined(tokens: &[Token]) -> String {
    tokens.iter().map(|token| token.norm.as_str()).collect::<Vec<_>>().join(" ")
}
