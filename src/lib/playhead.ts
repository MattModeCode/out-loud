import { wordTimes, type ReaderEvent } from "./api";

/**
 * Follows the reader's events and answers "what is playing right now":
 * the audio level for the waveform and the word being spoken.
 * Each chunk event arrives as its first sample plays, so the local clock
 * started there tracks the audio to within one output buffer.
 */
export class Playhead {
  generation = -1;
  chunkIndex = -1;
  text = "";
  words: string[] = [];
  starts: number[] = [];
  envelope: number[] = [];
  envelopeMs = 25;
  durationMs = 0;
  startedAt = 0;
  pausedAt = 0;
  paused = false;
  active = false;
  chunks: string[] = [];

  apply(e: ReaderEvent, now = performance.now()): void {
    switch (e.kind) {
      case "started":
        this.generation = e.generation;
        this.chunks = e.chunks;
        this.active = true;
        this.paused = false;
        this.chunkIndex = -1;
        this.text = "";
        this.words = [];
        this.envelope = [];
        break;
      case "chunk": {
        if (e.generation !== this.generation) return;
        const t = wordTimes(e.text, e.durationMs);
        this.chunkIndex = e.index;
        this.text = e.text;
        this.words = t.words;
        this.starts = t.starts;
        this.envelope = e.envelope;
        this.envelopeMs = e.envelopeMs;
        this.durationMs = e.durationMs;
        this.startedAt = now;
        break;
      }
      case "paused":
        if (e.generation !== this.generation) return;
        if (e.paused && !this.paused) this.pausedAt = now;
        if (!e.paused && this.paused) this.startedAt += now - this.pausedAt;
        this.paused = e.paused;
        break;
      case "finished":
        if (e.generation !== this.generation) return;
        this.active = false;
        this.paused = false;
        break;
    }
  }

  elapsed(now = performance.now()): number {
    return (this.paused ? this.pausedAt : now) - this.startedAt;
  }

  /** 0..1 loudness of the audio playing now. */
  level(now = performance.now()): number {
    if (!this.active || this.paused || !this.envelope.length) return 0;
    const i = Math.floor(this.elapsed(now) / this.envelopeMs);
    if (i < 0 || i >= this.envelope.length) return 0;
    const a = this.envelope[i];
    const b = this.envelope[Math.min(i + 1, this.envelope.length - 1)];
    const f = (this.elapsed(now) % this.envelopeMs) / this.envelopeMs;
    return a + (b - a) * f;
  }

  wordIndex(now = performance.now()): number {
    if (!this.words.length) return -1;
    const t = this.elapsed(now);
    let i = 0;
    while (i + 1 < this.starts.length && this.starts[i + 1] <= t) i++;
    return i;
  }

  /** Fraction of the whole selection read so far. */
  progress(now = performance.now()): number {
    if (!this.chunks.length || this.chunkIndex < 0) return 0;
    const within = this.durationMs ? Math.min(1, this.elapsed(now) / this.durationMs) : 0;
    return Math.min(1, (this.chunkIndex + within) / this.chunks.length);
  }
}
