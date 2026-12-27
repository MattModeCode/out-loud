//! The bundled voice catalogue.

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voice {
    pub id: &'static str,
    pub name: &'static str,
    pub accent: &'static str,
    pub gender: &'static str,
    /// espeak-ng language for phonemization.
    pub lang: &'static str,
    pub blurb: &'static str,
}

/// Heart is speaker 0 of the voices.bin that scripts/trim-voices.mjs writes.
pub const HEART: Voice = Voice {
    id: "kokoro:af_heart",
    name: "Heart",
    accent: "American",
    gender: "Female",
    lang: "en-us",
    blurb: "Warm and expressive.",
};

pub const VOICES: &[Voice] = &[HEART];

pub const DEFAULT_VOICE: &str = HEART.id;

pub fn find(id: &str) -> Option<&'static Voice> {
    VOICES.iter().find(|v| v.id == id)
}
