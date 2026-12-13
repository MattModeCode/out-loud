//! macOS selection capture: Accessibility API first, then a Cmd+C fallback
//! that puts the clipboard back exactly as it was.

use core_foundation::{
    base::{CFRelease, CFTypeRef, TCFType},
    boolean::CFBoolean,
    dictionary::CFDictionary,
    string::{CFString, CFStringRef},
};
use core_graphics::{
    event::{CGEvent, CGEventFlags, CGEventTapLocation},
    event_source::{CGEventSource, CGEventSourceStateID},
};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSData, NSString};
use std::{ffi::c_void, time::{Duration, Instant}};

type AXUIElementRef = *const c_void;
const AX_SUCCESS: i32 = 0;
/// Keycode for "c" on ANSI layouts; CGEvent maps it through the active layout.
const KEY_C: u16 = 8;
/// How long an app gets to answer Cmd+C before we give up.
const COPY_TIMEOUT: Duration = Duration::from_millis(250);
/// Per-call cap for Accessibility queries, so a hung app cannot stall reading.
const AX_TIMEOUT_SECS: f32 = 0.25;
/// Chromium and Electron build their tree on request; this is how long we wait for it.
const AX_TREE_WAIT: Duration = Duration::from_millis(150);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateSystemWide() -> AXUIElementRef;
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementCopyAttributeValue(el: AXUIElementRef, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetAttributeValue(el: AXUIElementRef, attr: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(el: AXUIElementRef, secs: f32) -> i32;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

fn trace(msg: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[capture] {msg}");
    }
}

pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Shows the system prompt that sends the user to Accessibility settings.
pub fn request_trust() -> bool {
    unsafe {
        let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
        let opts = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), CFBoolean::true_value().as_CFType())]);
        AXIsProcessTrustedWithOptions(opts.as_concrete_TypeRef() as *const c_void)
    }
}

/// Owned AX value released on drop.
struct Owned(CFTypeRef);
impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}

fn attr(el: AXUIElementRef, name: &str) -> Option<Owned> {
    let key = CFString::new(name);
    let mut out: CFTypeRef = std::ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(el, key.as_concrete_TypeRef(), &mut out) };
    (err == AX_SUCCESS && !out.is_null()).then_some(Owned(out))
}

fn as_string(v: &Owned) -> Option<String> {
    unsafe {
        let ty = core_foundation::base::CFGetTypeID(v.0);
        (ty == CFString::type_id()).then(|| CFString::wrap_under_get_rule(v.0 as CFStringRef).to_string())
    }
}

/// The app the user is working in. Chromium and Electron apps often do not
/// answer the system-wide query, so fall back to the frontmost process.
fn focused_app() -> Option<Owned> {
    let system = Owned(unsafe { AXUIElementCreateSystemWide() });
    unsafe { AXUIElementSetMessagingTimeout(system.0, AX_TIMEOUT_SECS) };
    if let Some(app) = attr(system.0, "AXFocusedApplication") {
        return Some(app);
    }
    let pid = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication()?.processIdentifier();
    let app = Owned(unsafe { AXUIElementCreateApplication(pid) });
    unsafe { AXUIElementSetMessagingTimeout(app.0, AX_TIMEOUT_SECS) };
    Some(app)
}

fn enable_tree(app: &Owned) {
    for flag in ["AXManualAccessibility", "AXEnhancedUserInterface"] {
        let key = CFString::new(flag);
        unsafe { AXUIElementSetAttributeValue(app.0, key.as_concrete_TypeRef(), CFBoolean::true_value().as_CFTypeRef()) };
    }
}

/// Selected text of the focused element, through the Accessibility API.
pub fn selected_text_ax() -> Option<String> {
    let Some(app) = focused_app() else {
        trace("ax: no frontmost application");
        return None;
    };
    enable_tree(&app);
    // the first query after enabling the tree can come back empty while it builds
    let deadline = Instant::now() + AX_TREE_WAIT;
    let focused = loop {
        if let Some(f) = attr(app.0, "AXFocusedUIElement") {
            break f;
        }
        if Instant::now() > deadline {
            trace("ax: no focused element");
            return None;
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    let Some(text) = attr(focused.0, "AXSelectedText").and_then(|v| as_string(&v)) else {
        trace("ax: focused element has no selected text");
        return None;
    };
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Everything on the general pasteboard, item by item and type by type.
pub struct Snapshot(Vec<Vec<(Retained<NSString>, Retained<NSData>)>>);

pub fn snapshot(pb: &NSPasteboard) -> Snapshot {
    let mut items = Vec::new();
    if let Some(list) = pb.pasteboardItems() {
        for item in list.iter() {
            let types = item.types();
            let entries = types
                .iter()
                .filter_map(|t| item.dataForType(&t).map(|d| (t.clone(), d)))
                .collect::<Vec<_>>();
            items.push(entries);
        }
    }
    Snapshot(items)
}

pub fn restore(pb: &NSPasteboard, snap: &Snapshot) {
    pb.clearContents();
    if snap.0.is_empty() {
        return;
    }
    let objects: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = snap
        .0
        .iter()
        .map(|entries| {
            let item = NSPasteboardItem::new();
            for (ty, data) in entries {
                item.setData_forType(data, ty);
            }
            ProtocolObject::from_retained(item)
        })
        .collect();
    pb.writeObjects(&NSArray::from_retained_slice(&objects));
}

fn press_copy() -> Option<()> {
    let src = CGEventSource::new(CGEventSourceStateID::HIDSystemState).ok()?;
    for down in [true, false] {
        let ev = CGEvent::new_keyboard_event(src.clone(), KEY_C, down).ok()?;
        // explicit flags: the user may still be holding Shift from the shortcut
        ev.set_flags(CGEventFlags::CGEventFlagCommand);
        ev.post(CGEventTapLocation::HID);
    }
    Some(())
}

/// Copies the selection with a synthetic Cmd+C, reads it, then restores the
/// previous clipboard contents byte-for-byte.
pub fn selected_text_clipboard() -> Option<String> {
    let pb = NSPasteboard::generalPasteboard();
    let before = pb.changeCount();
    let saved = snapshot(&pb);
    press_copy()?;
    let deadline = Instant::now() + COPY_TIMEOUT;
    while pb.changeCount() == before {
        if Instant::now() > deadline {
            // nothing was copied, so the clipboard was never touched
            trace("clipboard: app did not copy anything");
            return None;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    // let the source app finish writing every representation
    std::thread::sleep(Duration::from_millis(15));
    let text = pb.stringForType(unsafe { NSPasteboardTypeString }).map(|s| s.to_string());
    restore(&pb, &saved);
    text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uses a private named pasteboard so the user's clipboard is never touched.
    #[test]
    fn snapshot_restore_is_byte_identical() {
        let pb = NSPasteboard::pasteboardWithUniqueName();
        let a = NSPasteboardItem::new();
        a.setData_forType(&NSData::with_bytes(b"plain text"), unsafe { NSPasteboardTypeString });
        a.setData_forType(&NSData::with_bytes(&[0, 159, 146, 150, 255]), &NSString::from_str("com.example.binary"));
        let b = NSPasteboardItem::new();
        b.setData_forType(&NSData::with_bytes(b"second item"), unsafe { NSPasteboardTypeString });
        pb.clearContents();
        pb.writeObjects(&NSArray::from_retained_slice(&[
            ProtocolObject::from_retained(a),
            ProtocolObject::from_retained(b),
        ]));
        let snap = snapshot(&pb);
        pb.clearContents();
        pb.setString_forType(&NSString::from_str("clobbered"), unsafe { NSPasteboardTypeString });
        restore(&pb, &snap);
        let after = snapshot(&pb);
        let flat = |s: &Snapshot| -> Vec<Vec<(String, Vec<u8>)>> {
            s.0.iter().map(|i| i.iter().map(|(t, d)| (t.to_string(), d.to_vec())).collect()).collect()
        };
        assert_eq!(flat(&snap), flat(&after));
        assert_eq!(flat(&after)[0][1].1, vec![0, 159, 146, 150, 255]);
    }
}
