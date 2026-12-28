//! Copied text, and what password managers mark as private.
use crate::ports::{Clipboard, Copied, Refusal};
use std::{ptr, slice, thread, time::Duration};
use windows::{
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL},
        System::{DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData}, Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock}},
    },
    core::{HSTRING, Result, h},
};

/// `CF_UNICODETEXT`.
const TEXT: u32 = 13;
const TRIES: u32 = 5;

/// The clipboard of Windows.
pub struct Board;

/// Closes the clipboard when it goes, whatever happens before.
struct Opened;

impl Opened {
    /// Another app may be using it for a moment.
    fn new() -> Option<Self> {
        (0..TRIES).find_map(|attempt| {
            if attempt > 0 {
                thread::sleep(Duration::from_millis(20));
            }
            // SAFETY: takes no window; `Drop` closes it.
            unsafe { OpenClipboard(None) }.ok().map(|()| Self)
        })
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        // SAFETY: this thread opened it.
        let _ = unsafe { CloseClipboard() };
    }
}

fn has(format: u32) -> bool {
    // SAFETY: takes only a number.
    unsafe { IsClipboardFormatAvailable(format) }.is_ok()
}

fn number(format: &HSTRING) -> u32 {
    // SAFETY: the text ends in zero and outlives the call.
    unsafe { RegisterClipboardFormatW(format) }
}

/// The bytes of a format; the clipboard must be open.
fn bytes(format: u32) -> Option<Vec<u8>> {
    // SAFETY: the memory belongs to the clipboard, which stays open; it is locked while it is copied and its size is asked.
    unsafe {
        let memory = HGLOBAL(GetClipboardData(format).ok()?.0);
        let start = GlobalLock(memory);
        if start.is_null() {
            return None;
        }
        let copy = slice::from_raw_parts(start.cast::<u8>(), GlobalSize(memory)).to_vec();
        let _ = GlobalUnlock(memory);
        Some(copy)
    }
}

/// The three marks that password managers use; the third one is private only when it says no.
fn is_secret() -> bool {
    let forbids = |format: &HSTRING| { let format = number(format); has(format) && bytes(format).is_none_or(|value| value.iter().all(|byte| *byte == 0)) };
    has(number(h!("ExcludeClipboardContentFromMonitorProcessing"))) || has(number(h!("Clipboard Viewer Ignore"))) || forbids(h!("CanIncludeInClipboardHistory"))
}

fn write(text: &str) -> Result<()> {
    let letters: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the memory has room for every letter. Once accepted it belongs to the clipboard, and otherwise it is freed here.
    unsafe {
        EmptyClipboard()?;
        let memory = GlobalAlloc(GMEM_MOVEABLE, letters.len() * 2)?;
        let start = GlobalLock(memory).cast::<u16>();
        if !start.is_null() {
            ptr::copy_nonoverlapping(letters.as_ptr(), start, letters.len());
            let _ = GlobalUnlock(memory);
        }
        SetClipboardData(TEXT, Some(HANDLE(memory.0))).map(drop).inspect_err(|_| { let _ = GlobalFree(Some(memory)); })
    }
}

impl Clipboard for Board {
    fn read(&self) -> Option<Copied> {
        let _opened = Opened::new()?;
        let letters: Vec<u16> = bytes(TEXT)?.as_chunks().0.iter().map(|pair| u16::from_ne_bytes(*pair)).take_while(|letter| *letter != 0).collect();
        Some(Copied { text: String::from_utf16_lossy(&letters), is_secret: is_secret() })
    }
    fn write(&self, text: &str) -> std::result::Result<(), Refusal> {
        let _opened = Opened::new().ok_or(Refusal::Failed)?;
        Ok(write(text)?)
    }
    fn knows_secrets(&self) -> bool {
        true
    }
}
