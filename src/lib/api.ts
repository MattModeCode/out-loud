import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Model = "kokoro" | "supertonic";
export interface Voice {
  id: string;
  name: string;
  model: Model;
  sid: number;
  accent: string;
  gender: string;
  lang: string;
  blurb: string;
}
export type Theme = "aurora" | "ember" | "lagoon" | "paper";
export interface Settings {
  voice: string;
  speed: number;
  theme: Theme;
  hotkey: string;
  showOverlay: boolean;
  onboarded: boolean;
}
export interface UiState {
  settings: Settings;
  voices: Voice[];
  trusted: boolean;
  platform: "macos" | "windows" | "linux";
  version: string;
  bench: boolean;
}
export type ReaderEvent =
  | { kind: "started"; generation: number; voiceId: string; chunks: string[] }
  | { kind: "chunk"; generation: number; index: number; text: string; durationMs: number; envelope: number[]; envelopeMs: number }
  | { kind: "timing"; generation: number; captureMs: number; deviceMs: number; synthMs: number; firstAudioMs: number; chunkWords: number }
  | { kind: "paused"; generation: number; paused: boolean }
  | { kind: "finished"; generation: number; stopped: boolean }
  | { kind: "error"; message: string };

export interface Timing {
  voice: string;
  captureMs: number;
  synthMs: number;
  firstAudioMs: number;
}

export const api = {
  state: () => invoke<UiState>("get_state"),
  update: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  speak: (text: string) => invoke<number>("speak", { text }),
  preview: (voiceId: string) => invoke<number>("preview_voice", { voiceId }),
  stop: () => invoke<void>("stop"),
  togglePause: () => invoke<void>("toggle_pause"),
  requestAccess: () => invoke<boolean>("request_accessibility"),
  openAccessSettings: () => invoke<void>("open_accessibility_settings"),
  timings: () => invoke<Timing[]>("recent_timings"),
  reportFrames: (window: string, stats: Record<string, number>) => invoke<void>("report_frames", { window, stats }),
};

export const onReader = (f: (e: ReaderEvent) => void): Promise<UnlistenFn> => listen<ReaderEvent>("reader", (e) => f(e.payload));
export const onSettings = (f: (s: Settings) => void): Promise<UnlistenFn> => listen<Settings>("settings", (e) => f(e.payload));
export const onNotice = (f: (m: string) => void): Promise<UnlistenFn> => listen<string>("notice", (e) => f(e.payload));

/** "CommandOrControl+Shift+Space" -> display keycaps for this platform. */
export function keycaps(hotkey: string, platform: UiState["platform"]): string[] {
  const mac = platform === "macos";
  const names: Record<string, string> = {
    commandorcontrol: mac ? "⌘" : "Ctrl",
    cmdorctrl: mac ? "⌘" : "Ctrl",
    command: "⌘",
    cmd: "⌘",
    super: mac ? "⌘" : "Win",
    control: mac ? "⌃" : "Ctrl",
    ctrl: mac ? "⌃" : "Ctrl",
    shift: mac ? "⇧" : "Shift",
    alt: mac ? "⌥" : "Alt",
    option: "⌥",
    space: "Space",
    escape: "Esc",
    enter: "Return",
  };
  return hotkey.split("+").map((k) => names[k.toLowerCase()] ?? k.replace(/^Key/, "").replace(/^Digit/, ""));
}

/** Per-word start offsets (ms) for a chunk, weighted by word length plus a pause after punctuation. */
export function wordTimes(text: string, durationMs: number): { words: string[]; starts: number[] } {
  const words = text.split(/\s+/).filter(Boolean);
  const weight = (w: string) => w.length + 2 + (/[,;:]$/.test(w) ? 3 : 0) + (/[.!?]$/.test(w) ? 5 : 0);
  const total = words.reduce((s, w) => s + weight(w), 0) || 1;
  let acc = 0;
  const starts = words.map((w) => {
    const t = (acc / total) * durationMs;
    acc += weight(w);
    return t;
  });
  return { words, starts };
}

export function percentile(values: number[], p: number): number {
  if (!values.length) return 0;
  const s = [...values].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.round((s.length - 1) * p))];
}
