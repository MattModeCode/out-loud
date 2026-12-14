//! The reader: one thread that owns the models, renders chunks ahead of
//! playback and feeds them to the audio device.

use crate::{chunk, stream::{Control, Utterance}, tts::{Audio, Synth}, voices::{self, Model}};
use rodio::{DeviceSinkBuilder, MixerDeviceSink};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{atomic::{AtomicBool, AtomicU64, Ordering}, mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

/// Close the audio device after this long without speech, so an idle app
/// keeps no audio stream open (no CPU, no keeping headphones awake).
const DEVICE_IDLE_CLOSE: Duration = Duration::from_secs(45);
/// Rendered audio allowed to queue ahead of playback.
const MAX_QUEUED_CHUNKS: usize = 4;
/// Envelope resolution sent to the UI for the waveform.
const ENVELOPE_WINDOW_MS: u32 = 25;
/// Leading silence kept at the start of each chunk.
const LEAD_KEEP_MS: u32 = 8;
/// Trailing silence cap: a mid-sentence first chunk must flow into the next.
const TAIL_KEEP_MS_MID: u32 = 30;
const TAIL_KEEP_MS_SENTENCE: u32 = 220;
const SILENCE: f32 = 0.004;
/// 10 ms at 48 kHz.
const OUTPUT_BUFFER_FRAMES: u32 = 480;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Event {
    #[serde(rename_all = "camelCase")]
    Started { generation: u64, voice_id: String, chunks: Vec<String> },
    #[serde(rename_all = "camelCase")]
    Chunk { generation: u64, index: usize, text: String, duration_ms: u32, envelope: Vec<f32>, envelope_ms: u32 },
    #[serde(rename_all = "camelCase")]
    Timing { generation: u64, capture_ms: f32, device_ms: f32, synth_ms: f32, first_audio_ms: f32, chunk_words: usize },
    #[serde(rename_all = "camelCase")]
    Paused { generation: u64, paused: bool },
    #[serde(rename_all = "camelCase")]
    Finished { generation: u64, stopped: bool },
    #[serde(rename_all = "camelCase")]
    Error { message: String },
}

pub type Emit = Arc<dyn Fn(Event) + Send + Sync>;

pub struct SpeakRequest {
    pub text: String,
    pub voice_id: String,
    pub speed: f32,
    /// When the user asked (hotkey press); first-audio latency is measured from here.
    pub trigger: Instant,
    pub capture_ms: f32,
}

enum Command {
    Speak(SpeakRequest, u64),
    Warm(Model),
}

#[derive(Clone)]
pub struct Reader {
    tx: mpsc::Sender<Command>,
    generation: Arc<AtomicU64>,
    current: Arc<Mutex<Option<Arc<Control>>>>,
    rendering: Arc<AtomicBool>,
    emit: Emit,
}

impl Reader {
    pub fn spawn(models_dir: PathBuf, emit: Emit) -> Self {
        let (tx, rx) = mpsc::channel();
        let reader = Reader { tx, generation: Arc::new(AtomicU64::new(0)), current: Arc::default(), rendering: Arc::default(), emit };
        let worker = Worker { synth: Synth::new(models_dir), sink: None, last_used: Instant::now(), r: reader.clone() };
        thread::Builder::new().name("outloud-reader".into()).spawn(move || worker.run(rx)).expect("spawn reader");
        reader
    }

    /// Starts reading, replacing whatever is playing. Returns the generation id.
    pub fn speak(&self, req: SpeakRequest) -> u64 {
        self.cut();
        let generation = self.current();
        let _ = self.tx.send(Command::Speak(req, generation));
        generation
    }

    /// Preloads and warms a model in the background.
    pub fn warm(&self, model: Model) {
        let _ = self.tx.send(Command::Warm(model));
    }

    /// Stops immediately. Safe from any thread.
    pub fn stop(&self) {
        let before = self.generation.load(Ordering::SeqCst);
        if self.cut() {
            (self.emit)(Event::Finished { generation: before, stopped: true });
        }
    }

    /// True while the reader thread is rendering (a model run cannot be interrupted).
    pub fn is_rendering(&self) -> bool {
        self.rendering.load(Ordering::SeqCst)
    }

    /// Stops and waits (bounded) for any model run in flight to finish, so the
    /// process can exit without tearing ONNX Runtime down under a running session.
    pub fn shutdown(&self, timeout: Duration) {
        self.stop();
        let deadline = Instant::now() + timeout;
        while self.is_rendering() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn is_speaking(&self) -> bool {
        self.current.lock().unwrap().is_some()
    }

    pub fn toggle_pause(&self) {
        if let Some(c) = self.current.lock().unwrap().as_ref() {
            c.set_paused(!c.is_paused());
            (self.emit)(Event::Paused { generation: self.generation.load(Ordering::SeqCst), paused: c.is_paused() });
        }
    }

    /// Bumps the generation (abandoning in-flight rendering) and silences
    /// output. Returns whether something was playing.
    fn cut(&self) -> bool {
        self.generation.fetch_add(1, Ordering::SeqCst);
        match self.current.lock().unwrap().take() {
            Some(c) => { c.stop(); true }
            None => false,
        }
    }

    fn current(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

struct Worker {
    synth: Synth,
    sink: Option<MixerDeviceSink>,
    last_used: Instant,
    r: Reader,
}

impl Worker {
    fn run(mut self, rx: mpsc::Receiver<Command>) {
        let default = voices::find(voices::DEFAULT_VOICE).expect("default voice");
        // compiles the spoken-form regexes now rather than on the first hotkey press
        crate::chunk::chunks("v1 = 1.53 m/s at 3:45 pm on 2026-12-13, $5.20.");
        if let Err(e) = self.synth.warm(default.model) {
            (self.r.emit)(Event::Error { message: e });
        }
        loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Command::Warm(m)) => {
                    if let Err(e) = self.synth.warm(m) {
                        (self.r.emit)(Event::Error { message: e });
                    }
                }
                Ok(Command::Speak(req, generation)) => {
                    if generation == self.r.current() {
                        self.r.rendering.store(true, Ordering::SeqCst);
                        let result = self.speak(req, generation);
                        self.r.rendering.store(false, Ordering::SeqCst);
                        if let Err(e) = result {
                            (self.r.emit)(Event::Error { message: e });
                        }
                    }
                    self.last_used = Instant::now();
                }
                Err(mpsc::RecvTimeoutError::Timeout) => self.close_idle_device(),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn close_idle_device(&mut self) {
        if self.sink.is_some() && !self.r.is_speaking() && self.last_used.elapsed() > DEVICE_IDLE_CLOSE {
            self.sink = None;
        }
    }

    fn mixer(&mut self) -> Result<&rodio::mixer::Mixer, String> {
        if self.sink.is_none() {
            let mut sink = open_device().map_err(|e| format!("audio output: {e}"))?;
            sink.log_on_drop(false);
            self.sink = Some(sink);
        }
        Ok(self.sink.as_ref().expect("just opened").mixer())
    }

    fn speak(&mut self, req: SpeakRequest, generation: u64) -> Result<(), String> {
        let voice = voices::find(&req.voice_id).or_else(|| voices::find(voices::DEFAULT_VOICE)).expect("default voice");
        let chunks = chunk::chunks(&req.text);
        if chunks.is_empty() {
            return Ok(());
        }
        // Opening the device first lets its start-up overlap the first render.
        let t_device = Instant::now();
        self.mixer()?;
        let device_ms = ms(t_device.elapsed());
        (self.r.emit)(Event::Started { generation, voice_id: voice.id.to_string(), chunks: chunks.clone() });

        let first_words = chunks[0].split_whitespace().count();
        let first_sentence_is_split = chunks.len() > 1 && !chunks[0].ends_with(['.', '!', '?', '…']);
        let mut control: Option<Arc<Control>> = None;
        for (index, text) in chunks.iter().enumerate() {
            while control.as_ref().is_some_and(|c| c.pending() >= MAX_QUEUED_CHUNKS) {
                if self.r.current() != generation {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(30));
            }
            if self.r.current() != generation {
                return Ok(());
            }
            let t_synth = Instant::now();
            let audio = self.synth.speak(voice, text, req.speed, index == 0)?;
            let synth_ms = ms(t_synth.elapsed());
            let tail = if index == 0 && first_sentence_is_split { TAIL_KEEP_MS_MID } else { TAIL_KEEP_MS_SENTENCE };
            let audio = trim(audio, LEAD_KEEP_MS, tail);
            if audio.samples.is_empty() {
                continue;
            }
            let c = match &control {
                Some(c) => c.clone(),
                None => {
                    let (utterance, c) = Utterance::new(audio.sample_rate);
                    {
                        let mut current = self.r.current.lock().unwrap();
                        if self.r.current() != generation {
                            return Ok(());
                        }
                        *current = Some(c.clone());
                    }
                    self.mixer()?.add(utterance);
                    control = Some(c.clone());
                    c
                }
            };
            let duration_ms = (audio.samples.len() as u64 * 1000 / audio.sample_rate as u64) as u32;
            let envelope = envelope(&audio);
            let emit = self.r.emit.clone();
            let text = text.clone();
            let (trigger, capture_ms) = (req.trigger, req.capture_ms);
            c.push(audio.samples, Some(Box::new(move || {
                if index == 0 {
                    emit(Event::Timing { generation, capture_ms, device_ms, synth_ms, first_audio_ms: ms(trigger.elapsed()), chunk_words: first_words });
                }
                emit(Event::Chunk { generation, index, text, duration_ms, envelope, envelope_ms: ENVELOPE_WINDOW_MS });
            })));
        }
        if let Some(c) = control {
            let emit = self.r.emit.clone();
            let current = self.r.current.clone();
            let mine = c.clone();
            c.push(Vec::new(), Some(Box::new(move || {
                let mut cur = current.lock().unwrap();
                if cur.as_ref().is_some_and(|x| Arc::ptr_eq(x, &mine)) {
                    *cur = None;
                    drop(cur);
                    emit(Event::Finished { generation, stopped: false });
                }
            })));
            c.close();
        }
        Ok(())
    }
}

/// Opens the default output with a small fixed buffer (low output latency).
/// rodio's default asks for 2048 frames, which AirPods and other Bluetooth
/// outputs refuse, so fall back to whatever the device supports.
fn open_device() -> Result<MixerDeviceSink, rodio::DeviceSinkError> {
    let builder = || match std::env::var("OUTLOUD_OUTPUT_DEVICE") {
        // a named device never falls back to the default, so a test or bench run
        // cannot end up on speakers it was told to avoid
        Ok(want) => DeviceSinkBuilder::from_device(named_output_device(&want).ok_or(rodio::DeviceSinkError::NoDevice)?),
        Err(_) => DeviceSinkBuilder::from_default_device(),
    };
    builder()?
        .with_buffer_size(rodio::cpal::BufferSize::Fixed(OUTPUT_BUFFER_FRAMES))
        .open_stream()
        .or_else(|_| builder()?.open_sink_or_fallback())
}

/// `OUTLOUD_OUTPUT_DEVICE=<name>` routes output to a named device (benchmarks
/// use a virtual device so nobody hears hundreds of test phrases).
fn named_output_device(want: &str) -> Option<rodio::cpal::Device> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    rodio::cpal::default_host()
        .output_devices()
        .ok()?
        .find(|d| d.description().is_ok_and(|n| n.to_string().contains(want)))
}

fn ms(d: Duration) -> f32 {
    d.as_secs_f32() * 1000.0
}

/// Trims silence so the first audible sample is not delayed by padding.
pub fn trim(audio: Audio, lead_keep_ms: u32, tail_keep_ms: u32) -> Audio {
    let s = &audio.samples;
    let per_ms = audio.sample_rate as usize / 1000;
    let Some(first) = s.iter().position(|x| x.abs() > SILENCE) else {
        return Audio { samples: Vec::new(), sample_rate: audio.sample_rate };
    };
    let last = s.iter().rposition(|x| x.abs() > SILENCE).unwrap_or(first);
    let start = first.saturating_sub(lead_keep_ms as usize * per_ms);
    let end = (last + tail_keep_ms as usize * per_ms).min(s.len());
    let mut samples = s[start..end].to_vec();
    // 3 ms fade on both ends avoids clicks at chunk joins
    let fade = (3 * per_ms).min(samples.len() / 2);
    for i in 0..fade {
        let g = i as f32 / fade as f32;
        samples[i] *= g;
        let j = samples.len() - 1 - i;
        samples[j] *= g;
    }
    Audio { samples, sample_rate: audio.sample_rate }
}

/// RMS per window, normalized to 0..1, for the UI waveform.
pub fn envelope(audio: &Audio) -> Vec<f32> {
    let win = (audio.sample_rate * ENVELOPE_WINDOW_MS / 1000).max(1) as usize;
    let rms: Vec<f32> = audio.samples.chunks(win).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let peak = rms.iter().cloned().fold(1e-6, f32::max);
    rms.iter().map(|r| (r / peak).min(1.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(lead: usize, body: usize, tail: usize) -> Audio {
        let mut samples = vec![0.0; lead];
        samples.extend((0..body).map(|i| (i as f32 * 0.1).sin() * 0.5 + 0.1));
        samples.extend(vec![0.0; tail]);
        Audio { samples, sample_rate: 24_000 }
    }

    #[test]
    fn trim_drops_leading_silence_and_caps_tail() {
        let a = trim(tone(24_000, 2_400, 24_000), 8, 30);
        assert!(a.samples.len() <= 2_400 + 8 * 24 + 30 * 24 + 1, "{}", a.samples.len());
        assert!(a.samples.len() >= 2_400);
    }

    #[test]
    fn trim_of_silence_is_empty() {
        assert!(trim(tone(1000, 0, 1000), 8, 30).samples.is_empty());
    }

    #[test]
    fn envelope_is_normalized() {
        let e = envelope(&tone(0, 24_000, 0));
        assert_eq!(e.len(), 40);
        assert!(e.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(e.iter().any(|v| *v > 0.99));
    }
}
