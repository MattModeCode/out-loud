//! Local neural text-to-speech over sherpa-onnx.
//!
//! `OfflineTts` wraps a raw C pointer, so a `Synth` lives on one thread (the
//! reader thread) and is never shared.

use crate::voices::{Model, Voice};
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig,
    OfflineTtsModelConfig, OfflineTtsSupertonicModelConfig,
};
use std::{collections::HashMap, path::{Path, PathBuf}};

pub const KOKORO_DIR: &str = "kokoro-multi-lang-v1_0";
pub const SUPERTONIC_DIR: &str = "sherpa-onnx-supertonic-3-tts-int8-2026-05-11";
/// Flow-matching steps for Supertonic. The opening chunk uses fewer steps
/// because its render time is the user's wait; later chunks render while
/// earlier ones play, so they get the full-quality count.
const SUPERTONIC_STEPS_FIRST: i32 = 2;
const SUPERTONIC_STEPS: i32 = 5;
/// Thread counts that measured fastest on an M5 Pro (tried 4/6/8/12):
/// Kokoro keeps scaling to 12, Supertonic peaks at 8.
const KOKORO_THREADS: usize = 12;
const SUPERTONIC_THREADS: usize = 8;

pub struct Audio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

pub struct Synth {
    models_dir: PathBuf,
    kokoro: Option<OfflineTts>,
    supertonic: Option<OfflineTts>,
}

fn threads(model: Model) -> i32 {
    let cap = match model {
        Model::Kokoro => KOKORO_THREADS,
        Model::Supertonic => SUPERTONIC_THREADS,
    };
    std::thread::available_parallelism().map_or(4, |n| n.get().min(cap)) as i32
}

fn path(dir: &Path, file: &str) -> Option<String> {
    Some(dir.join(file).to_string_lossy().into_owned())
}

impl Synth {
    pub fn new(models_dir: impl Into<PathBuf>) -> Self {
        Self { models_dir: models_dir.into(), kokoro: None, supertonic: None }
    }

    fn create(&self, model: Model) -> Result<OfflineTts, String> {
        let base = match model {
            Model::Kokoro => self.models_dir.join(KOKORO_DIR),
            Model::Supertonic => self.models_dir.join(SUPERTONIC_DIR),
        };
        if !base.is_dir() {
            return Err(format!("voice files missing: {}", base.display()));
        }
        let mut cfg = OfflineTtsModelConfig { num_threads: threads(model), ..Default::default() };
        match model {
            Model::Kokoro => {
                cfg.kokoro = OfflineTtsKokoroModelConfig {
                    model: path(&base, "model.onnx"),
                    voices: path(&base, "voices.bin"),
                    tokens: path(&base, "tokens.txt"),
                    length_scale: 1.0,
                    ..Default::default()
                }
            }
            Model::Supertonic => {
                cfg.supertonic = OfflineTtsSupertonicModelConfig {
                    duration_predictor: path(&base, "duration_predictor.int8.onnx"),
                    text_encoder: path(&base, "text_encoder.int8.onnx"),
                    vector_estimator: path(&base, "vector_estimator.int8.onnx"),
                    vocoder: path(&base, "vocoder.int8.onnx"),
                    tts_json: path(&base, "tts.json"),
                    unicode_indexer: path(&base, "unicode_indexer.bin"),
                    voice_style: path(&base, "voice.bin"),
                }
            }
        }
        OfflineTts::create(&OfflineTtsConfig { model: cfg, ..Default::default() })
            .ok_or_else(|| format!("could not load {model:?} from {}", base.display()))
    }

    /// Loads a model and renders one throwaway phrase so ONNX Runtime's lazy
    /// initialization never lands on a real request.
    pub fn warm(&mut self, model: Model) -> Result<(), String> {
        let slot = match model {
            Model::Kokoro => &self.kokoro,
            Model::Supertonic => &self.supertonic,
        };
        if slot.is_some() {
            return Ok(());
        }
        let tts = self.create(model)?;
        match model {
            Model::Kokoro => self.kokoro = Some(tts),
            Model::Supertonic => self.supertonic = Some(tts),
        }
        let probe = crate::voices::VOICES.iter().find(|v| v.model == model).expect("catalogue has every model");
        self.speak(probe, "Ready.", 1.0, true).map(|_| ())
    }

    pub fn is_loaded(&self, model: Model) -> bool {
        match model {
            Model::Kokoro => self.kokoro.is_some(),
            Model::Supertonic => self.supertonic.is_some(),
        }
    }

    /// Renders `text` in `voice` at `speed` (1.0 = natural).
    pub fn speak(&mut self, voice: &Voice, text: &str, speed: f32, opening: bool) -> Result<Audio, String> {
        if !self.is_loaded(voice.model) {
            self.warm(voice.model)?;
        }
        let speed = speed.clamp(0.5, 2.5);
        let (tts, cfg, input) = match voice.model {
            Model::Kokoro => {
                let ph = piper_phonemize::phonemize(text, voice.lang).ok_or("phonemizer failed")?;
                let cps: Vec<Vec<i32>> = (0..ph.num_sentences())
                    .map(|i| ph.get_phonemes(i).unwrap_or_default().into_iter().map(|c| c as i32).collect())
                    .filter(|v: &Vec<i32>| !v.is_empty())
                    .collect();
                if cps.is_empty() {
                    return Ok(Audio { samples: Vec::new(), sample_rate: 24_000 });
                }
                let cfg = GenerationConfig { sid: voice.sid, speed, phoneme_codepoints: Some(cps), ..Default::default() };
                (self.kokoro.as_ref().expect("warmed"), cfg, "")
            }
            Model::Supertonic => {
                let mut extra = HashMap::new();
                extra.insert("lang".to_string(), serde_json::json!("en"));
                let cfg = GenerationConfig { sid: voice.sid, speed, num_steps: if opening { SUPERTONIC_STEPS_FIRST } else { SUPERTONIC_STEPS }, extra: Some(extra), ..Default::default() };
                (self.supertonic.as_ref().expect("warmed"), cfg, text)
            }
        };
        let audio = tts
            .generate_with_config(input, &cfg, None::<fn(&[f32], f32) -> bool>)
            .ok_or("speech generation failed")?;
        Ok(Audio { samples: audio.samples().to_vec(), sample_rate: audio.sample_rate() as u32 })
    }
}
