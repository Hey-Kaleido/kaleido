//! Switches, power and the pointer of Linux. Each desktop has its own way, so what one lacks is said.
use super::{bus, is_wayland, run, screen::screen, start};
use crate::ports::{Battery, Machine, Refusal, Switches};
use kaleido_domain::Appearance;
use std::{collections::HashMap, env, fs, path::{Path, PathBuf}};
use zbus::{blocking::Proxy, zvariant::Value};

const SCHEMA: &str = "org.gnome.desktop.interface";
const BATTERIES: &str = "/sys/class/power_supply";
/// Terminals and the word that comes before the program.
const TERMINALS: [(&str, &[&str]); 10] = [
    ("xdg-terminal-exec", &[]), ("x-terminal-emulator", &["-e"]), ("gnome-terminal", &["--"]), ("ptyxis", &["--"]), ("kgx", &["-e"]),
    ("konsole", &["-e"]), ("kitty", &[]), ("alacritty", &["-e"]), ("foot", &[]), ("xterm", &["-e"]),
];

/// This computer.
pub struct Computer;

fn first(tries: &[(&str, &[&str])]) -> Result<(), Refusal> {
    tries.iter().map(|(program, words)| start(program, words)).find(Result::is_ok).unwrap_or(Err(Refusal::Unsupported))
}

fn autostart() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("autostart/kaleido.desktop"))
}

fn fact(folder: &Path, name: &str) -> Option<String> {
    fs::read_to_string(folder.join(name)).ok().map(|text| text.trim().to_owned())
}

/// The first battery of the computer; a mouse has one too, but it says so.
fn battery(place: &Path) -> Option<Battery> {
    let all = fs::read_dir(place).ok()?.flatten().map(|entry| entry.path());
    let mine = |folder: &PathBuf| fact(folder, "type").as_deref() == Some("Battery") && fact(folder, "scope").as_deref() != Some("Device");
    let folder = all.filter(mine).min()?;
    let percent = fact(&folder, "capacity")?.parse::<u8>().ok()?.min(100);
    Some(Battery { percent, is_charging: fact(&folder, "status").is_some_and(|status| status != "Discharging") })
}

/// The picker of the desktop, which asks what to take.
fn screenshot() -> Result<(), Refusal> {
    let portal = Proxy::new(bus().ok_or(Refusal::Unsupported)?, "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Screenshot");
    let options = HashMap::from([("interactive", Value::from(true))]);
    portal.map_err(|_| Refusal::Unsupported)?.call_method("Screenshot", &("", options)).map(drop).map_err(|_| Refusal::Unsupported)
}

/// GNOME tells it also on Wayland.
fn gnome_idle() -> Option<f64> {
    let monitor = Proxy::new(bus()?, "org.gnome.Mutter.IdleMonitor", "/org/gnome/Mutter/IdleMonitor/Core", "org.gnome.Mutter.IdleMonitor").ok()?;
    monitor.call::<_, _, u64>("GetIdletime", &()).ok().map(|milliseconds| milliseconds as f64 / 1000.0)
}

fn sleep_gnome() -> Result<(), Refusal> {
    let screen = Proxy::new(bus().ok_or(Refusal::Unsupported)?, "org.gnome.Mutter.DisplayConfig", "/org/gnome/Mutter/DisplayConfig", "org.gnome.Mutter.DisplayConfig");
    // Three is off, until a key or the pointer.
    screen.and_then(|screen| Ok(screen.set_property("PowerSaveMode", 3i32)?)).map_err(|_| Refusal::Unsupported)
}

impl Machine for Computer {
    fn switches(&self) -> Switches {
        let has_wifi = run("nmcli", &["--terse", "--fields", "TYPE", "device"]).is_ok_and(|kinds| kinds.lines().any(|kind| kind == "wifi"));
        let wifi = has_wifi.then(|| run("nmcli", &["radio", "wifi"]).ok()).flatten().map(|state| state.trim() == "enabled");
        let dark = run("gsettings", &["get", SCHEMA, "color-scheme"]).ok().map(|look| look.contains("prefer-dark"));
        Switches { wifi, dark }
    }
    fn set_wifi(&self, on: bool) -> Result<(), Refusal> {
        run("nmcli", &["radio", "wifi", if on { "on" } else { "off" }]).map(drop)
    }
    fn set_look(&self, look: Appearance) -> Result<(), Refusal> {
        let (scheme, theme) = if look == Appearance::Dark { ("prefer-dark", "BreezeDark") } else { ("default", "BreezeLight") };
        if env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| desktop.contains("KDE")) {
            run("plasma-apply-colorscheme", &[theme])?;
        }
        run("gsettings", &["set", SCHEMA, "color-scheme", scheme]).map(drop)
    }
    fn open_bluetooth(&self) -> Result<(), Refusal> {
        first(&[("gnome-control-center", &["bluetooth"]), ("systemsettings", &["kcm_bluetooth"]), ("blueman-manager", &[])])
    }
    fn sleep_display(&self) -> Result<(), Refusal> {
        if is_wayland() { sleep_gnome().or_else(|_| run("kscreen-doctor", &["--dpms", "off"]).map(drop)) } else { run("xset", &["dpms", "force", "off"]).map(drop) }
    }
    fn screenshot(&self) -> Result<(), Refusal> {
        screenshot()
    }
    fn battery(&self) -> Option<Battery> {
        battery(Path::new(BATTERIES))
    }
    fn open_terminal(&self, words: &[String]) -> Result<(), Refusal> {
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        TERMINALS.iter().map(|(terminal, before)| start(terminal, &[before, &words[..]].concat())).find(Result::is_ok).unwrap_or(Err(Refusal::Unsupported))
    }
    fn opens_at_login(&self) -> bool {
        autostart().is_some_and(|file| file.exists())
    }
    fn set_opens_at_login(&self, on: bool) -> Result<(), Refusal> {
        let file = autostart().ok_or(Refusal::Unsupported)?;
        let write = || {
            if !on {
                return if file.exists() { fs::remove_file(&file) } else { Ok(()) };
            }
            // An AppImage runs from a place that changes each time.
            let app = env::var_os("APPIMAGE").map(PathBuf::from).map_or_else(env::current_exe, Ok)?;
            fs::create_dir_all(file.parent().unwrap_or(Path::new("/")))?;
            fs::write(&file, format!("[Desktop Entry]\nType=Application\nName=Kaleido\nExec={}\n", quoted(&app.display().to_string())))
        };
        write().map_err(|_| Refusal::Failed)
    }
    /// Wayland lets no program move the pointer.
    fn can_nudge(&self) -> bool {
        !is_wayland() && screen().is_some()
    }
    fn nudge(&self) {
        if let Some(screen) = screen().filter(|_| self.can_nudge()) {
            screen.nudge();
        }
    }
    /// Just now when nobody tells, so nothing is done by mistake.
    fn seconds_since_input(&self) -> f64 {
        gnome_idle().or_else(|| screen().filter(|_| !is_wayland())?.seconds_since_input()).unwrap_or_default()
    }
    fn chime(&self) {
        let _ = first(&[("canberra-gtk-play", &["--id=message-new-instant"]), ("pw-play", &["/usr/share/sounds/freedesktop/stereo/message.oga"])]);
    }
    fn is_covered(&self) -> bool {
        screen().is_some_and(|screen| screen.is_covered())
    }
    fn front(&self) -> Option<u64> {
        screen()?.front().map(u64::from)
    }
    fn bring_front(&self, window: u64) {
        if let (Some(screen), Ok(window)) = (screen(), u32::try_from(window)) {
            screen.bring_front(window);
        }
    }
}

/// A path as an entry wants it.
fn quoted(path: &str) -> String {
    let safe = path.chars().flat_map(|letter| match letter {
        '"' | '`' | '$' | '\\' => vec!['\\', '\\', letter],
        '%' => vec!['%', '%'],
        _ => vec![letter],
    });
    format!("\"{}\"", safe.collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battery_of_a_mouse_is_not_the_one_of_the_computer() {
        let place = env::temp_dir().join(format!("kaleido-power-{}", std::process::id()));
        for (name, facts) in [("AC", vec![("type", "Mains")]), ("BAT0", vec![("type", "Battery"), ("capacity", "81\n"), ("status", "Charging")]), ("A-mouse", vec![("type", "Battery"), ("scope", "Device"), ("capacity", "5")])] {
            fs::create_dir_all(place.join(name)).unwrap();
            facts.into_iter().for_each(|(fact, value)| fs::write(place.join(name).join(fact), value).unwrap());
        }
        let found = battery(&place);
        fs::remove_dir_all(&place).unwrap();
        assert_eq!(found, Some(Battery { percent: 81, is_charging: true }));
    }

    #[test]
    fn a_path_cannot_become_code() {
        assert_eq!(quoted("/opt/my app/$x%"), "\"/opt/my app/\\\\$x%%\"");
    }
}
