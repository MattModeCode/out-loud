use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_HOTKEY: &str = "CommandOrControl+Shift+Space";
pub const THEMES: &[&str] = &["aurora", "ember", "lagoon", "paper"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub voice: String,
    pub speed: f32,
    pub theme: String,
    pub hotkey: String,
    pub show_overlay: bool,
    pub onboarded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            voice: outloud_engine::voices::DEFAULT_VOICE.to_string(),
            speed: 1.0,
            theme: "aurora".into(),
            hotkey: DEFAULT_HOTKEY.into(),
            show_overlay: true,
            onboarded: false,
        }
    }
}

impl Settings {
    /// Clamps or replaces anything out of range, so a hand-edited or stale
    /// file can never put the app in a bad state.
    pub fn sanitized(mut self) -> Self {
        let d = Settings::default();
        if outloud_engine::voices::find(&self.voice).is_none() {
            self.voice = d.voice;
        }
        if !self.speed.is_finite() {
            self.speed = 1.0;
        }
        self.speed = self.speed.clamp(0.5, 2.0);
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = d.theme;
        }
        if self.hotkey.trim().is_empty() {
            self.hotkey = d.hotkey;
        }
        self
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .sanitized()
    }

    /// Writes atomically (temp file + rename) so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp: PathBuf = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_repairs_bad_values() {
        let s = Settings { voice: "nope".into(), speed: f32::NAN, theme: "neon".into(), hotkey: " ".into(), ..Default::default() }.sanitized();
        assert_eq!(s, Settings::default());
        // a voice removed in an update falls back to Heart
        let old = Settings { voice: "supertonic:f4".into(), ..Default::default() }.sanitized();
        assert_eq!(old.voice, "kokoro:af_heart");
        assert_eq!(Settings { speed: 9.0, ..Default::default() }.sanitized().speed, 2.0);
    }

    #[test]
    fn save_then_load_round_trips_and_missing_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("outloud-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings { speed: 1.4, theme: "ember".into(), ..Default::default() };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
