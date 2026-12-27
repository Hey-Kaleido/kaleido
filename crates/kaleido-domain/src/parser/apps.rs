//! What people call each kind of app, in both languages.
use super::tokenize;
use crate::AppRole;

const AROUND: &[&str] = &["el", "la", "los", "las", "the", "mi", "mis", "my", "un", "una", "a", "an", "app", "aplicacion", "de", "por", "favor", "please"];
const ROLES: &[(AppRole, &[&str])] = &[
    (AppRole::Calendar, &["calendario", "agenda", "calendar"]),
    (AppRole::Browser, &["navegador", "internet", "la web", "browser", "web browser", "web"]),
    (AppRole::Mail, &["correo", "correos", "correo electronico", "email", "emails", "mail", "inbox", "bandeja de entrada"]),
    (AppRole::Music, &["musica", "reproductor", "reproductor de musica", "music", "player", "music player"]),
    (AppRole::Notes, &["notas", "notes"]),
    (AppRole::Terminal, &["terminal", "consola", "linea de comandos", "console", "command line"]),
    (AppRole::Files, &["archivos", "carpetas", "explorador de archivos", "files", "folders", "file explorer", "file manager"]),
    (AppRole::Messages, &["mensajes", "messages", "texts"]),
    (AppRole::Maps, &["mapas", "mapa", "maps", "map"]),
    (AppRole::Photos, &["fotos", "galeria", "photos", "gallery"]),
    (AppRole::Reminders, &["recordatorios", "pendientes", "tareas", "reminders", "tasks", "to do list", "todo list"]),
    (AppRole::Calculator, &["calculadora", "calculator"]),
    (AppRole::SystemSettings, &["ajustes", "configuracion", "preferencias", "ajustes del sistema", "settings", "preferences", "system settings"]),
    (AppRole::Store, &["tienda", "tienda de apps", "tienda de aplicaciones", "app store", "store"]),
];

/// The kind of app a name stands for; none when it is the name of an app.
pub(crate) fn role(name: &str) -> Option<AppRole> {
    let words: Vec<_> = tokenize(name).into_iter().map(|token| token.norm).collect();
    let of = |words: &[String]| {
        let text = words.join(" ");
        ROLES.iter().find(|(_, names)| names.contains(&text.as_str())).map(|(role, _)| *role)
    };
    let around = |word: &String| AROUND.contains(&word.as_str());
    let start = words.iter().position(|word| !around(word))?;
    let end = words.iter().rposition(|word| !around(word))? + 1;
    of(&words).or_else(|| of(&words[start..end]))
}
