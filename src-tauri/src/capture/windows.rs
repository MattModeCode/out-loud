//! Windows selection capture: UI Automation first, then a Ctrl+C fallback
//! that puts every clipboard format back as it was.

use std::time::{Duration, Instant};
use windows::{
    core::Interface,
    Win32::{
        Foundation::{HANDLE, HGLOBAL},
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
            DataExchange::{
                CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
                GetClipboardSequenceNumber, OpenClipboard, SetClipboardData,
            },
            Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE},
        },
        UI::{
            Accessibility::{CUIAutomation, IUIAutomation, IUIAutomationTextPattern, UIA_TextPatternId},
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
                KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
            },
        },
    },
};

const CF_UNICODETEXT: u32 = 13;
/// GDI-handle formats are not HGLOBAL memory; Windows re-synthesizes them
/// from the DIB/text formats we do restore.
const HANDLE_FORMATS: &[u32] = &[2, 3, 9, 14, 0x0082, 0x008E];
const COPY_TIMEOUT: Duration = Duration::from_millis(250);
const MODIFIER_RELEASE_TIMEOUT: Duration = Duration::from_millis(400);

pub fn is_trusted() -> bool {
    true
}

pub fn request_trust() -> bool {
    true
}

pub fn selected_text_ax() -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
        let el = uia.GetFocusedElement().ok()?;
        let pattern = el.GetCurrentPattern(UIA_TextPatternId).ok()?;
        let text_pattern: IUIAutomationTextPattern = pattern.cast().ok()?;
        let ranges = text_pattern.GetSelection().ok()?;
        let mut out = String::new();
        for i in 0..ranges.Length().ok()? {
            let t = ranges.GetElement(i).ok()?.GetText(-1).ok()?.to_string();
            out.push_str(&t);
        }
        let out = out.trim().to_string();
        (!out.is_empty()).then_some(out)
    }
}

struct Clipboard;
impl Clipboard {
    fn open() -> Option<Self> {
        for _ in 0..10 {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Some(Clipboard);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }
}
impl Drop for Clipboard {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

fn snapshot() -> Vec<(u32, Vec<u8>)> {
    let Some(_c) = Clipboard::open() else { return Vec::new() };
    let mut out = Vec::new();
    let mut fmt = 0;
    loop {
        fmt = unsafe { EnumClipboardFormats(fmt) };
        if fmt == 0 {
            break;
        }
        if HANDLE_FORMATS.contains(&fmt) {
            continue;
        }
        unsafe {
            let Ok(h) = GetClipboardData(fmt) else { continue };
            let g = HGLOBAL(h.0);
            let size = GlobalSize(g);
            let p = GlobalLock(g) as *const u8;
            if p.is_null() {
                continue;
            }
            out.push((fmt, std::slice::from_raw_parts(p, size).to_vec()));
            let _ = GlobalUnlock(g);
        }
    }
    out
}

fn restore(saved: &[(u32, Vec<u8>)]) {
    let Some(_c) = Clipboard::open() else { return };
    unsafe {
        let _ = EmptyClipboard();
        for (fmt, bytes) in saved {
            let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else { continue };
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() {
                continue;
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            let _ = GlobalUnlock(g);
            let _ = SetClipboardData(*fmt, Some(HANDLE(g.0)));
        }
    }
}

fn read_text() -> Option<String> {
    let _c = Clipboard::open()?;
    unsafe {
        let h = GetClipboardData(CF_UNICODETEXT).ok()?;
        let g = HGLOBAL(h.0);
        let p = GlobalLock(g) as *const u16;
        if p.is_null() {
            return None;
        }
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        let _ = GlobalUnlock(g);
        Some(s)
    }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } },
    }
}

/// Ctrl+C while the user still holds Shift or Alt from the shortcut would be a
/// different command (Ctrl+Shift+C opens dev tools in browsers), so wait.
fn wait_for_modifiers_released() {
    let deadline = Instant::now() + MODIFIER_RELEASE_TIMEOUT;
    let held = || [VK_SHIFT, VK_MENU, VK_CONTROL, VK_LWIN, VK_RWIN].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } as u16 & 0x8000 != 0);
    while held() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn selected_text_clipboard() -> Option<String> {
    wait_for_modifiers_released();
    let before = unsafe { GetClipboardSequenceNumber() };
    let saved = snapshot();
    let c = VIRTUAL_KEY(b'C' as u16);
    let inputs = [key(VK_CONTROL, false), key(c, false), key(c, true), key(VK_CONTROL, true)];
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    let deadline = Instant::now() + COPY_TIMEOUT;
    while unsafe { GetClipboardSequenceNumber() } == before {
        if Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    std::thread::sleep(Duration::from_millis(15));
    let text = read_text();
    restore(&saved);
    text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_restore_round_trips_bytes() {
        let custom = unsafe { windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::w!("OutLoudTest")) };
        let original = vec![(custom, vec![0u8, 159, 146, 150, 255])];
        restore(&original);
        let snap = snapshot();
        assert!(snap.iter().any(|(f, b)| *f == custom && b.starts_with(&[0, 159, 146, 150, 255])), "{snap:?}");
    }
}
