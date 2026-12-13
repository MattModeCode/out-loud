//! Reads the user's current text selection in whatever app is in front.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;

#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Accessibility,
    Clipboard,
}

/// Selected text and how it was read. Accessibility is tried first because it
/// is fast and never touches the clipboard.
#[cfg(any(target_os = "macos", windows))]
pub fn selection() -> Option<(String, Method)> {
    if let Some(t) = platform::selected_text_ax() {
        return Some((t, Method::Accessibility));
    }
    platform::selected_text_clipboard().map(|t| (t, Method::Clipboard))
}

#[cfg(any(target_os = "macos", windows))]
pub fn is_trusted() -> bool {
    platform::is_trusted()
}

#[cfg(any(target_os = "macos", windows))]
pub fn request_trust() -> bool {
    platform::request_trust()
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn selection() -> Option<(String, Method)> {
    None
}
#[cfg(not(any(target_os = "macos", windows)))]
pub fn is_trusted() -> bool {
    true
}
#[cfg(not(any(target_os = "macos", windows)))]
pub fn request_trust() -> bool {
    true
}
