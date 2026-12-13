//! Latency and rendering harness.
//!   bench latency <models> <runs> [voice-prefix]  -> JSON on stdout
//!   bench render  <models> <sentences.txt> <outdir> -> one WAV per voice
use outloud_engine::{reader::{Event, Reader, SpeakRequest}, tts::Synth, voices::VOICES};
use std::{sync::{mpsc, Arc, Mutex}, time::{Duration, Instant}};

fn pct(v: &mut [f32], p: f32) -> f32 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f32 - 1.0) * p).round() as usize]
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("latency") => latency(&a[2], a[3].parse().unwrap(), a.get(4).cloned().unwrap_or_default()),
        Some("render") => render(&a[2], &a[3], &a[4]),
        _ => eprintln!("usage: bench latency <models> <runs> [prefix] | bench render <models> <sentences> <outdir>"),
    }
}

fn latency(models: &str, runs: usize, prefix: String) {
    let (tx, rx) = mpsc::channel::<Event>();
    let tx = Mutex::new(tx);
    let reader = Reader::spawn(models.into(), Arc::new(move |e| { let _ = tx.lock().unwrap().send(e); }));
    reader.warm(outloud_engine::voices::Model::Supertonic);
    std::thread::sleep(Duration::from_secs(3));
    let texts: Vec<&str> = include_str!("../../../../bench/sentences.txt").lines().collect();
    let mut rows = Vec::new();
    for v in VOICES.iter().filter(|v| v.id.starts_with(&prefix)) {
        let (mut first, mut synth, mut device) = (vec![], vec![], vec![]);
        for i in 0..runs {
            while reader.is_rendering() { std::thread::sleep(Duration::from_millis(5)); }
            std::thread::sleep(Duration::from_millis(50));
            while rx.try_recv().is_ok() {}
            let g = reader.speak(SpeakRequest { text: texts[i % texts.len()].into(), voice_id: v.id.into(), speed: 1.0, trigger: Instant::now(), capture_ms: 0.0 });
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Ok(Event::Timing { generation, first_audio_ms, synth_ms, device_ms, .. }) if generation == g => {
                        first.push(first_audio_ms); synth.push(synth_ms); device.push(device_ms); break;
                    }
                    Ok(Event::Error { message }) => panic!("{message}"),
                    Ok(_) => {}
                    Err(_) => panic!("no audio within 5 s for {}", v.id),
                }
            }
            std::thread::sleep(Duration::from_millis(120));
            reader.stop();
        }
        let row = serde_json::json!({ "voice": v.id, "runs": runs,
            "first_audio_p50": pct(&mut first.clone(), 0.5), "first_audio_p95": pct(&mut first, 0.95),
            "synth_p50": pct(&mut synth.clone(), 0.5), "synth_p95": pct(&mut synth, 0.95),
            "device_p95": pct(&mut device, 0.95) });
        eprintln!("{row}");
        rows.push(row);
    }
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
    reader.shutdown(Duration::from_secs(5));
}

fn render(models: &str, sentences: &str, out: &str) {
    let text = std::fs::read_to_string(sentences).unwrap();
    std::fs::create_dir_all(out).unwrap();
    let mut synth = Synth::new(models);
    for v in VOICES {
        for (i, line) in text.lines().enumerate() {
            let a = synth.speak(v, line, 1.0, false).unwrap();
            let spec = hound::WavSpec { channels: 1, sample_rate: a.sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
            let mut w = hound::WavWriter::create(format!("{out}/{}-{i:02}.wav", v.id.replace(':', "_")), spec).unwrap();
            for s in a.samples { w.write_sample((s.clamp(-1.0, 1.0) * 32767.0) as i16).unwrap(); }
            w.finalize().unwrap();
        }
        eprintln!("rendered {}", v.id);
    }
}
