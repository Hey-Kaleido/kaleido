//! Installed and open programs.
use super::{taken, use_com};
use crate::ports::{Apps, Named, Refusal};
use std::{collections::HashMap, path::Path, process::Command, ptr, slice, sync::{LazyLock, Mutex}, thread};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, WPARAM},
        Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::{Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize, IBindCtx}, Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW}},
        UI::{
            Shell::{BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING},
            WindowsAndMessaging::{EnumChildWindows, EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE, WS_EX_TOOLWINDOW},
        },
    },
    core::{BOOL, HSTRING, PWSTR, Result},
};

const LONGEST_PATH: usize = 1024;
/// The frame of the apps from the store; the app itself lives in a window inside.
const FRAME: &str = "applicationframehost.exe";

/// A program that runs.
#[derive(Clone)]
pub struct Program {
    /// Its file, in lower case: it stays the same after an update.
    pub id: String,
    /// Its name on screen.
    pub name: String,
}

/// Programs of Windows.
pub struct Programs;

/// The program of a process. None when Windows does not let it be seen.
pub fn program(process: u32) -> Option<Program> {
    let mut path = [0; LONGEST_PATH];
    let mut size = path.len() as u32;
    // SAFETY: the size is the one of the buffer, and the handle is closed here.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let read = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut size);
        let _ = CloseHandle(handle);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..size as usize]);
    static NAMES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);
    let name = NAMES.lock().unwrap_or_else(|broken| broken.into_inner()).entry(path.clone()).or_insert_with(|| described(&path)).clone();
    Some(Program { id: Path::new(&path).file_name()?.to_string_lossy().to_lowercase(), name })
}

/// The name its maker wrote in the file, or else the one of the file.
fn described(path: &str) -> String {
    let stem = Path::new(path).file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    description(path).map(|name| name.trim().to_owned()).filter(|name| !name.is_empty()).unwrap_or(stem)
}

fn description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    // SAFETY: every pointer Windows returns points inside `data`, which outlives them, with the length it says.
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()).ok().filter(|()| size > 0)?;
        let query = |key: String| {
            let (mut value, mut length) = (ptr::null_mut(), 0);
            VerQueryValueW(data.as_ptr().cast(), &HSTRING::from(key), &mut value, &mut length).as_bool().then_some((value, length as usize)).filter(|(value, length)| !value.is_null() && *length > 0)
        };
        let (language, _) = query(r"\VarFileInfo\Translation".into()).filter(|(_, length)| *length >= 4)?;
        let language = slice::from_raw_parts(language.cast::<u16>(), 2);
        let (text, length) = query(format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", language[0], language[1]))?;
        Some(String::from_utf16_lossy(slice::from_raw_parts(text.cast::<u16>(), length)).trim_end_matches('\0').to_owned())
    }
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    // SAFETY: `windows` passes its own list, which outlives the search.
    unsafe { (*(list.0 as *mut Vec<HWND>)).push(window) };
    true.into()
}

fn windows(inside: Option<HWND>) -> Vec<HWND> {
    let mut list = Vec::new();
    let place = LPARAM(&raw mut list as isize);
    // SAFETY: both searches end before they return, so `list` is still alive.
    unsafe {
        match inside {
            Some(window) => { let _ = EnumChildWindows(Some(window), Some(collect), place); }
            None => { let _ = EnumWindows(Some(collect), place); }
        }
    }
    list
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: writes one number.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

/// Whether the user would call it an open window: the ones of the taskbar.
fn is_seen(window: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: the only pointer is to a number of the size it says.
    unsafe {
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size_of::<u32>() as u32);
        IsWindowVisible(window).as_bool() && cloaked == 0 && GetWindow(window, GW_OWNER).is_err() && GetWindowTextLengthW(window) > 0
            && GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    }
}

/// Every open window with its program, without the ones of Kaleido.
fn seen() -> Vec<(HWND, Program)> {
    let of = |window: HWND| {
        let process = process_of(window);
        let app = program(process).filter(|_| process != std::process::id())?;
        if app.id != FRAME {
            return Some((window, app));
        }
        let guest = windows(Some(window)).into_iter().map(process_of).find(|inside| *inside != process)?;
        Some((window, program(guest)?))
    };
    windows(None).into_iter().filter(|window| is_seen(*window)).filter_map(of).collect()
}

/// What the start menu lists. The shell wants a thread of its own kind, so it gets one.
fn installed() -> Vec<Named> {
    let look = || -> Result<Vec<Named>> {
        // SAFETY: plain calls to objects of COM that this function owns; the texts are freed by `taken`.
        unsafe {
            let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
            let items: IEnumShellItems = folder.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)?;
            let mut found = Vec::new();
            loop {
                let mut next = [None];
                if items.Next(&mut next, None).is_err() {
                    break;
                }
                let [Some(item)] = next else { break };
                if let (Ok(id), Ok(name)) = (item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING), item.GetDisplayName(SIGDN_NORMALDISPLAY)) {
                    found.push(Named { id: taken(id), name: taken(name) });
                }
            }
            Ok(found)
        }
    };
    let search = thread::spawn(move || {
        // SAFETY: opened and closed on the same thread, after its objects are gone.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let found = look();
            CoUninitialize();
            found
        }
    });
    search.join().ok().and_then(Result::ok).unwrap_or_default()
}

impl Apps for Programs {
    fn installed(&self) -> Vec<Named> {
        installed()
    }
    fn open(&self) -> Vec<Named> {
        use_com();
        let mut apps: Vec<_> = seen().into_iter().map(|(_, app)| Named { id: app.id, name: app.name }).collect();
        apps.sort_by_key(|app| (app.name.to_lowercase(), app.id.clone()));
        apps.dedup_by(|one, other| one.id == other.id);
        apps
    }
    fn launch(&self, id: &str) -> std::result::Result<(), Refusal> {
        // The explorer opens it as the start menu does. It always returns an error code, even when it works.
        Command::new("explorer.exe").arg(format!(r"shell:AppsFolder\{id}")).spawn().map(drop).map_err(|_| Refusal::Failed)
    }
    fn quit(&self, id: &str) -> std::result::Result<(), Refusal> {
        let mut result = Err(Refusal::Failed);
        for (window, _) in seen().into_iter().filter(|(_, app)| app.id == id) {
            // SAFETY: the same message as its close button; the app may still ask to save.
            unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }?;
            result = Ok(());
        }
        result
    }
}
