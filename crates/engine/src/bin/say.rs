//! Speak-on-demand helper for other apps (Freefall): `say <models> [voice-id] [speed]`.
//! One line of text per stdin line; PCM16 mono 24 kHz on stdout, each chunk
//! prefixed by its byte length as a little-endian u32. The caller stops it by killing it.
use outloud_engine::{chunk, tts::Synth, voices};
use std::io::{BufRead, Write};

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let models = a.get(1).ok_or("usage: say <models> [voice-id] [speed]")?;
    // an unknown or removed voice id speaks as Heart
    let voice = a.get(2).and_then(|id| voices::find(id)).unwrap_or(&voices::HEART);
    let speed = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let mut synth = Synth::new(models);
    synth.warm()?;
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        for text in chunk::chunks(&line) {
            let audio = synth.speak(voice, &text, speed)?;
            let pcm: Vec<u8> = audio.samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
            out.write_all(&(pcm.len() as u32).to_le_bytes())
                .and_then(|_| out.write_all(&pcm))
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
