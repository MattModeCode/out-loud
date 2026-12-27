//! Local neural text-to-speech over sherpa-onnx.
//!
//! `OfflineTts` wraps a raw C pointer, so a `Synth` lives on one thread (the
//! reader thread) and is never shared.

use crate::voices::Voice;
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig, OfflineTtsModelConfig};
use std::path::{Path, PathBuf};

pub const KOKORO_DIR: &str = "kokoro-multi-lang-v1_0";
/// Kokoro keeps scaling to 12 threads on an M5 Pro (tried 4/6/8/12).
const KOKORO_THREADS: usize = 12;
/// One speaker's style vectors: the size of a voices.bin trimmed to Heart.
const VOICES_BYTES: u64 = 510 * 256 * 4;

pub struct Audio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

pub struct Synth {
    models_dir: PathBuf,
    tts: Option<OfflineTts>,
}

fn path(dir: &Path, file: &str) -> Option<String> {
    Some(dir.join(file).to_string_lossy().into_owned())
}

impl Synth {
    pub fn new(models_dir: impl Into<PathBuf>) -> Self {
        Self { models_dir: models_dir.into(), tts: None }
    }

    fn create(&self) -> Result<OfflineTts, String> {
        let base = self.models_dir.join(KOKORO_DIR);
        if !base.is_dir() {
            return Err(format!("voice files missing: {}", base.display()));
        }
        // an untrimmed voices.bin would silently speak as speaker 0, not Heart
        if std::fs::metadata(base.join("voices.bin")).map_or(true, |m| m.len() != VOICES_BYTES) {
            return Err(format!("voice files out of date, run `npm run models`: {}", base.display()));
        }
        let mut cfg = OfflineTtsModelConfig {
            num_threads: std::thread::available_parallelism().map_or(4, |n| n.get().min(KOKORO_THREADS)) as i32,
            ..Default::default()
        };
        cfg.kokoro = OfflineTtsKokoroModelConfig {
            model: path(&base, "model.onnx"),
            voices: path(&base, "voices.bin"),
            tokens: path(&base, "tokens.txt"),
            length_scale: 1.0,
            ..Default::default()
        };
        OfflineTts::create(&OfflineTtsConfig { model: cfg, ..Default::default() })
            .ok_or_else(|| format!("could not load the voice from {}", base.display()))
    }

    /// Loads the model and renders one throwaway phrase so ONNX Runtime's lazy
    /// initialization never lands on a real request.
    pub fn warm(&mut self) -> Result<(), String> {
        if self.tts.is_some() {
            return Ok(());
        }
        self.tts = Some(self.create()?);
        self.speak(&crate::voices::HEART, "Ready.", 1.0).map(|_| ())
    }

    /// Renders `text` in `voice` at `speed` (1.0 = natural).
    pub fn speak(&mut self, voice: &Voice, text: &str, speed: f32) -> Result<Audio, String> {
        self.warm()?;
        let ph = piper_phonemize::phonemize(text, voice.lang).ok_or("phonemizer failed")?;
        let cps: Vec<Vec<i32>> = (0..ph.num_sentences())
            .map(|i| ph.get_phonemes(i).unwrap_or_default().into_iter().map(|c| c as i32).collect())
            .filter(|v: &Vec<i32>| !v.is_empty())
            .collect();
        if cps.is_empty() {
            return Ok(Audio { samples: Vec::new(), sample_rate: 24_000 });
        }
        let cfg = GenerationConfig { sid: 0, speed: speed.clamp(0.5, 2.5), phoneme_codepoints: Some(cps), ..Default::default() };
        let audio = self.tts.as_ref().expect("warmed")
            .generate_with_config("", &cfg, None::<fn(&[f32], f32) -> bool>)
            .ok_or("speech generation failed")?;
        Ok(Audio { samples: audio.samples().to_vec(), sample_rate: audio.sample_rate() as u32 })
    }
}
