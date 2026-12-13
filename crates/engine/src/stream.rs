//! A gapless, instantly stoppable utterance stream for rodio's mixer.
//!
//! The renderer pushes segments; the audio thread pulls samples. The lock is
//! taken only when the audio thread moves to the next segment, never per sample.

use rodio::{ChannelCount, SampleRate, Source};
use std::{
    collections::VecDeque,
    num::NonZero,
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc, Mutex},
    time::Duration,
};

pub type OnStart = Box<dyn FnOnce() + Send>;

struct Segment {
    samples: Vec<f32>,
    on_start: Option<OnStart>,
}

#[derive(Default)]
pub struct Control {
    queue: Mutex<VecDeque<Segment>>,
    queued: AtomicUsize,
    stopped: AtomicBool,
    paused: AtomicBool,
    closed: AtomicBool,
}

impl Control {
    /// Queues audio; `on_start` runs on the audio thread as its first sample plays.
    pub fn push(&self, samples: Vec<f32>, on_start: Option<OnStart>) {
        self.queue.lock().unwrap().push_back(Segment { samples, on_start });
        self.queued.fetch_add(1, Ordering::SeqCst);
    }
    /// No more segments will come: the stream ends once the queue drains.
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
    /// Segments queued but not yet started.
    pub fn pending(&self) -> usize {
        self.queued.load(Ordering::SeqCst)
    }
}

pub struct Utterance {
    rate: SampleRate,
    control: Arc<Control>,
    current: Vec<f32>,
    pos: usize,
}

impl Utterance {
    pub fn new(sample_rate: u32) -> (Self, Arc<Control>) {
        let control = Arc::new(Control::default());
        let rate = NonZero::new(sample_rate.max(1)).expect("nonzero");
        (Self { rate, control: control.clone(), current: Vec::new(), pos: 0 }, control)
    }
}

impl Iterator for Utterance {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let c = &self.control;
        if c.stopped.load(Ordering::Relaxed) {
            return None;
        }
        if c.paused.load(Ordering::Relaxed) {
            return Some(0.0);
        }
        if self.pos >= self.current.len() {
            let next = c.queue.lock().unwrap().pop_front();
            match next {
                Some(mut seg) => {
                    c.queued.fetch_sub(1, Ordering::SeqCst);
                    if let Some(f) = seg.on_start.take() {
                        f();
                    }
                    self.current = seg.samples;
                    self.pos = 0;
                    if self.current.is_empty() {
                        return Some(0.0);
                    }
                }
                // drained and finished
                None if c.closed.load(Ordering::SeqCst) => return None,
                // renderer is behind: hold the line with silence
                None => return Some(0.0),
            }
        }
        let s = self.current[self.pos];
        self.pos += 1;
        Some(s)
    }
}

impl Source for Utterance {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    #[test]
    fn plays_segments_in_order_and_fires_callbacks_once() {
        let (mut u, c) = Utterance::new(24_000);
        let hits = Arc::new(AtomicU32::new(0));
        let h = hits.clone();
        c.push(vec![0.1, 0.2], Some(Box::new(move || { h.fetch_add(1, Ordering::SeqCst); })));
        c.push(vec![0.3], None);
        c.close();
        let out: Vec<f32> = u.by_ref().collect();
        assert_eq!(out, vec![0.1, 0.2, 0.3]);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn underrun_yields_silence_until_closed() {
        let (mut u, c) = Utterance::new(24_000);
        assert_eq!(u.next(), Some(0.0));
        c.push(vec![0.5], None);
        assert_eq!(u.next(), Some(0.5));
        c.close();
        assert_eq!(u.next(), None);
    }

    #[test]
    fn stop_ends_immediately_and_pause_outputs_silence() {
        let (mut u, c) = Utterance::new(24_000);
        c.push(vec![0.5; 100], None);
        assert_eq!(u.next(), Some(0.5));
        c.set_paused(true);
        assert_eq!(u.next(), Some(0.0));
        c.set_paused(false);
        assert_eq!(u.next(), Some(0.5));
        c.stop();
        assert_eq!(u.next(), None);
    }
}
