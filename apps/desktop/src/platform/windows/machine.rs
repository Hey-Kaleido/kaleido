//! Switches, power and the pointer of Windows.
use super::use_com;
use crate::ports::{Battery, Machine, Refusal, Switches};
use kaleido_domain::Appearance;
use std::{env, os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::{
    Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState},
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::{Diagnostics::Debug::MessageBeep, Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS}, SystemInformation::GetTickCount, Threading::CREATE_NEW_CONSOLE},
        UI::{
            Input::KeyboardAndMouse::{GetLastInputInfo, INPUT, INPUT_0, INPUT_MOUSE, LASTINPUTINFO, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput},
            Shell::{QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
            WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, HWND_BROADCAST, MB_ICONASTERISK, SC_MONITORPOWER, SendNotifyMessageW, SetForegroundWindow, WM_SETTINGCHANGE, WM_SYSCOMMAND},
        },
    },
    core::{Result, w},
};
use windows_registry::CURRENT_USER;

const LOOK: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const LOGIN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Kaleido";
/// What Windows writes when a computer has no battery, or does not know.
const NO_BATTERY: u8 = 128;
const UNKNOWN: u8 = 255;
const SCREEN_OFF: isize = 2;

/// This computer.
pub struct Computer;

fn wifi() -> Result<Radio> {
    use_com();
    Radio::GetRadiosAsync()?.join()?.into_iter().find(|radio| radio.Kind().is_ok_and(|kind| kind == RadioKind::WiFi)).ok_or_else(windows::core::Error::empty)
}

fn set_wifi(on: bool) -> Result<bool> {
    let radio = wifi()?;
    let is_allowed = Radio::RequestAccessAsync()?.join()? == RadioAccessStatus::Allowed;
    Ok(is_allowed && radio.SetStateAsync(if on { RadioState::On } else { RadioState::Off })?.join()? == RadioAccessStatus::Allowed)
}

fn set_look(look: Appearance) -> Result<()> {
    let is_light = u32::from(look == Appearance::Light);
    let key = CURRENT_USER.create(LOOK)?;
    key.set_u32("AppsUseLightTheme", is_light)?;
    key.set_u32("SystemUsesLightTheme", is_light)?;
    // SAFETY: the text is static, and nobody is waited for.
    unsafe { SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w!("ImmersiveColorSet").as_ptr() as isize)) }
}

fn open(address: &str) -> std::result::Result<(), Refusal> {
    open::that_detached(address).map_err(|_| Refusal::Failed)
}

/// The file of a program, as the terminal would find it. A script of `npm` ends in `.cmd` and Windows does not look for it by itself.
fn found(program: &str) -> Option<PathBuf> {
    let folders = env::var_os("PATH")?;
    env::split_paths(&folders).flat_map(|folder| ["exe", "cmd", "bat"].map(|ending| folder.join(program).with_extension(ending))).find(|file| file.is_file())
}

impl Machine for Computer {
    fn switches(&self) -> Switches {
        let is_light = CURRENT_USER.open(LOOK).and_then(|key| key.get_u32("AppsUseLightTheme"));
        Switches { wifi: wifi().and_then(|radio| radio.State()).ok().map(|state| state == RadioState::On), dark: is_light.ok().map(|is_light| is_light == 0) }
    }
    fn set_wifi(&self, on: bool) -> std::result::Result<(), Refusal> {
        if set_wifi(on)? { Ok(()) } else { Err(Refusal::Failed) }
    }
    fn set_look(&self, look: Appearance) -> std::result::Result<(), Refusal> {
        Ok(set_look(look)?)
    }
    fn open_bluetooth(&self) -> std::result::Result<(), Refusal> {
        open("ms-settings:bluetooth")
    }
    fn sleep_display(&self) -> std::result::Result<(), Refusal> {
        // SAFETY: takes only numbers, and nobody is waited for.
        Ok(unsafe { SendNotifyMessageW(HWND_BROADCAST, WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(SCREEN_OFF)) }?)
    }
    fn screenshot(&self) -> std::result::Result<(), Refusal> {
        open("ms-screenclip:")
    }
    fn battery(&self) -> Option<Battery> {
        let mut power = SYSTEM_POWER_STATUS::default();
        // SAFETY: writes one structure.
        unsafe { GetSystemPowerStatus(&mut power) }.ok()?;
        let has_battery = power.BatteryFlag != UNKNOWN && power.BatteryFlag & NO_BATTERY == 0 && power.BatteryLifePercent <= 100;
        has_battery.then_some(Battery { percent: power.BatteryLifePercent, is_charging: power.ACLineStatus == 1 })
    }
    fn open_terminal(&self, words: &[String]) -> std::result::Result<(), Refusal> {
        let (program, rest) = words.split_first().ok_or(Refusal::Failed)?;
        let program = found(program).ok_or(Refusal::Failed)?;
        // Rust escapes the words, also for a script, and refuses the ones it cannot. The console is the one the user chose.
        Command::new(program).args(rest).current_dir(dirs::home_dir().unwrap_or_default()).creation_flags(CREATE_NEW_CONSOLE.0).spawn().map(drop).map_err(|_| Refusal::Failed)
    }
    fn opens_at_login(&self) -> bool {
        CURRENT_USER.open(LOGIN).and_then(|key| key.get_string(NAME)).is_ok()
    }
    fn set_opens_at_login(&self, on: bool) -> std::result::Result<(), Refusal> {
        let key = CURRENT_USER.create(LOGIN)?;
        if !on {
            return Ok(key.remove_value(NAME)?);
        }
        let app = env::current_exe().map_err(|_| Refusal::Failed)?;
        Ok(key.set_string(NAME, format!("\"{}\"", app.display()))?)
    }
    fn can_nudge(&self) -> bool {
        true
    }
    fn nudge(&self) {
        let step = |dx| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dwFlags: MOUSEEVENTF_MOVE, ..Default::default() } } };
        // SAFETY: the size is the one of each element.
        unsafe { SendInput(&[step(1), step(-1)], size_of::<INPUT>() as i32) };
    }
    fn seconds_since_input(&self) -> f64 {
        let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: the structure carries its own size and outlives the call.
        let now = unsafe { GetLastInputInfo(&mut last).as_bool().then(|| GetTickCount()) };
        now.map_or(0.0, |now| f64::from(now.wrapping_sub(last.dwTime)) / 1000.0)
    }
    fn chime(&self) {
        // SAFETY: takes only a number.
        let _ = unsafe { MessageBeep(MB_ICONASTERISK) };
    }
    fn is_covered(&self) -> bool {
        // SAFETY: takes nothing.
        unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&state))
    }
    fn front(&self) -> Option<u64> {
        // SAFETY: takes nothing.
        let window = unsafe { GetForegroundWindow() };
        (!window.is_invalid()).then_some(window.0 as u64)
    }
    fn bring_front(&self, window: u64) {
        let mut owner = 0;
        // SAFETY: a window that no longer exists is refused by Windows.
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut owner));
            // The user may already be somewhere else.
            if owner == std::process::id() {
                let _ = SetForegroundWindow(HWND(window as *mut _));
            }
        }
    }
}
