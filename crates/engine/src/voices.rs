//! The bundled voice catalogue.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    /// Kokoro-82M: the most natural voices.
    Kokoro,
    /// Supertonic 3: the fastest voices.
    Supertonic,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voice {
    pub id: &'static str,
    pub name: &'static str,
    pub model: Model,
    pub sid: i32,
    pub accent: &'static str,
    pub gender: &'static str,
    /// espeak-ng language for Kokoro phonemization; ignored by Supertonic.
    pub lang: &'static str,
    pub blurb: &'static str,
}

const fn k(id: &'static str, name: &'static str, sid: i32, accent: &'static str, gender: &'static str, blurb: &'static str) -> Voice {
    let lang = if accent.as_bytes()[0] == b'B' { "en-gb-x-rp" } else { "en-us" };
    Voice { id, name, model: Model::Kokoro, sid, accent, gender, lang, blurb }
}

const fn s(id: &'static str, name: &'static str, sid: i32, gender: &'static str, blurb: &'static str) -> Voice {
    Voice { id, name, model: Model::Supertonic, sid, accent: "American", gender, lang: "en", blurb }
}

/// Speaker ids follow the `id2speaker` metadata of kokoro-multi-lang-v1_0 and
/// the voice order of Supertonic 3's voice.bin.
pub const VOICES: &[Voice] = &[
    k("kokoro:af_heart", "Heart", 3, "American", "Female", "Warm and expressive."),
    k("kokoro:af_bella", "Bella", 2, "American", "Female", "Bright, lively narrator."),
    k("kokoro:af_nicole", "Nicole", 6, "American", "Female", "Soft, close-mic whisper."),
    k("kokoro:af_sarah", "Sarah", 9, "American", "Female", "Clear and even."),
    k("kokoro:af_kore", "Kore", 5, "American", "Female", "Calm and grounded."),
    k("kokoro:af_nova", "Nova", 7, "American", "Female", "Crisp, modern."),
    k("kokoro:am_michael", "Michael", 16, "American", "Male", "Steady documentary tone."),
    k("kokoro:am_fenrir", "Fenrir", 14, "American", "Male", "Deep and confident."),
    k("kokoro:am_puck", "Puck", 18, "American", "Male", "Upbeat and quick."),
    k("kokoro:am_echo", "Echo", 12, "American", "Male", "Relaxed, conversational."),
    k("kokoro:bf_emma", "Emma", 21, "British", "Female", "Polished British reader."),
    k("kokoro:bf_isabella", "Isabella", 22, "British", "Female", "Gentle British storyteller."),
    k("kokoro:bm_george", "George", 26, "British", "Male", "Classic British narrator."),
    k("kokoro:bm_fable", "Fable", 25, "British", "Male", "Animated British voice."),
    k("kokoro:bm_lewis", "Lewis", 27, "British", "Male", "Low, measured British voice."),
    s("supertonic:f1", "Swift F1", 0, "Female", "Fastest engine. Light and clear."),
    s("supertonic:f2", "Swift F2", 1, "Female", "Fastest engine. Warm."),
    s("supertonic:f3", "Swift F3", 2, "Female", "Fastest engine. Bright."),
    s("supertonic:f4", "Swift F4", 3, "Female", "Soft and quick. The default, first word in about 115 ms."),
    s("supertonic:f5", "Swift F5", 4, "Female", "Fastest engine. Firm."),
    s("supertonic:m1", "Swift M1", 5, "Male", "Fastest engine. Even."),
    s("supertonic:m2", "Swift M2", 6, "Male", "Fastest engine. Deep."),
    s("supertonic:m3", "Swift M3", 7, "Male", "Fastest engine. Friendly."),
    s("supertonic:m4", "Swift M4", 8, "Male", "Fastest engine. Crisp."),
    s("supertonic:m5", "Swift M5", 9, "Male", "Fastest engine. Mellow."),
];

pub const DEFAULT_VOICE: &str = "supertonic:f4";

pub fn find(id: &str) -> Option<&'static Voice> {
    VOICES.iter().find(|v| v.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_default_exists() {
        let mut ids: Vec<_> = VOICES.iter().map(|v| v.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), VOICES.len());
        assert!(find(DEFAULT_VOICE).is_some());
    }

    #[test]
    fn british_voices_phonemize_as_british() {
        assert!(VOICES.iter().filter(|v| v.accent == "British").all(|v| v.lang == "en-gb-x-rp"));
    }
}
