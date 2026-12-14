<div align="center">
  <img src="assets/logo.svg" alt="Out loud" width="96" height="96"><h1>Out loud</h1>
  <p>Highlight text in any app, press one shortcut, and hear it read in a natural voice that runs entirely on your computer.</p>
</div>

![Out loud main window: a northern lights banner with the shortcut keys, a Reader panel holding a sample passage above a waveform and a Read aloud button, and a Voices list with Heart selected](assets/readme/main.png)

## How it works

1. **Highlight text.** Select a paragraph in a browser, a PDF, your editor, Word or anywhere else.
2. **Press the shortcut.** **Cmd+Shift+Space** on a Mac, **Ctrl+Shift+Space** on Windows. Press it again to stop.
3. **Listen.** The first word plays in about a tenth of a second, and the floating player shows each line as it is read, with **Pause** and **Stop**.

<img src="assets/readme/reading.gif" alt="Floating player reading the sample passage, with the word being spoken highlighted as it moves along the line, a progress bar, and pause and stop buttons" width="100%">

*The floating player during a real read, recorded from the installed app.*

## What you get

| Feature | Details |
|---|---|
| **Starts straight away** | Speech is rendered a few words at a time and streamed, so the first word plays before the rest of the passage exists. Measured times are in [Speed](#speed) below. |
| **25 local voices** | 15 **Studio** voices (Kokoro-82M, American and British, female and male) and 10 **Swift** voices (Supertonic 3) that start soonest. Search and preview them in **Voices**. |
| **Reads it the way a person would** | `v1 = 1.53 m/s` is read "v one equals one point five three metres per second". Units, equations, money, dates, times, years, phone numbers and links are rewritten before speaking. |
| **Leaves your clipboard as it was** | Text is read through the accessibility API. Apps that do not expose it to the API (Safari, Word, VS Code) get a quick copy, and your clipboard is put back exactly as it was. |
| **Floating player and themes** | The player never takes focus from your app. Pick **Aurora**, **Ember**, **Lagoon** or **Paper** in **Settings > Appearance**, and set the rate from 0.5× to 2× in **Settings > Listening**. |
| **No network** | No account, no analytics, no updates check. Once installed it makes no network requests at all. |

## Install

Download the installer from the [latest release](../../releases/latest). The app is ad hoc signed and not notarized, so each system asks you to confirm once.

| Platform | Steps |
|---|---|
| **Mac** (macOS 13 or newer, Apple silicon) | Open `Out.loud_0.1.0_aarch64.dmg`, drag **Out loud** to Applications, then choose **Open Anyway** in **System Settings > Privacy & Security**. On first read, allow **Out loud** in **Privacy & Security > Accessibility** so it can see your selection. Each new version asks again, because ad hoc signed builds look like a new app to macOS. |
| **Windows** (64-bit) | Run `Out.loud_0.1.0_x64-setup.exe` and choose **More info** then **Run anyway** if SmartScreen prompts. No extra permission is needed. |

The installers are large (about 450 MB) because both voice models ship inside them; nothing is downloaded later.

Build from source (Rust stable, Node 22 or newer):

```sh
npm install
npm run models        # downloads the two voice models into models/
npm run tauri build   # writes the app and installer under target/release/bundle
```

## Speed

Time from the selected text reaching the reader to the first sound reaching the output device, 100 reads per voice on an M5 Pro MacBook Pro, from `bench latency`. Reading the selection adds 1–45 ms before that in most apps, and up to about 70 ms where the clipboard fallback is used ([capture results](bench/results/capture-macos.md)). The app shows your own end-to-end times, shortcut press included, in **Settings > Speed & privacy**.

| Voices | First word, median | First word, 95th percentile | Under 150 ms |
|---|---|---|---|
| **Swift** (10 voices) | 113–119 ms | 126–132 ms | all 10 |
| **Studio** (15 voices) | 160–211 ms | 193–274 ms | none |

Swift voices start under 150 ms at the 95th percentile once the text is in hand. Studio voices do not: the wall is the model run on the three-word opening chunk (synthesis is 97% of the median; the stream and audio device add about 5 ms). Studio voices are the more natural ones, so the choice is yours in **Voices**; the default is the fastest Swift voice.

<details>
<summary>How the time is spent, and how to measure it yourself</summary>

- **Opening chunk**: the first one to three words are synthesized on their own, then each later chunk is rendered while the previous one plays.
- **Models stay warm**: the default model loads and renders a short warm-up line at startup; the audio device opens on first use and closes after 45 seconds of silence.
- **Every voice** (first word p50, p95, then synthesis p95):

  | Voice | p50 | p95 | Synthesis p95 |
  |---|---|---|---|
  | Swift F1 | 117 ms | 131 ms | 122 ms |
  | Swift F2 | 116 ms | 130 ms | 122 ms |
  | Swift F3 | 118 ms | 129 ms | 122 ms |
  | Swift F4 | 113 ms | 126 ms | 118 ms |
  | Swift F5 | 116 ms | 130 ms | 122 ms |
  | Swift M1 | 119 ms | 130 ms | 126 ms |
  | Swift M2 | 117 ms | 128 ms | 122 ms |
  | Swift M3 | 114 ms | 130 ms | 125 ms |
  | Swift M4 | 117 ms | 130 ms | 125 ms |
  | Swift M5 | 117 ms | 132 ms | 125 ms |
  | Heart | 185 ms | 244 ms | 230 ms |
  | Bella | 188 ms | 230 ms | 227 ms |
  | Nicole | 211 ms | 263 ms | 254 ms |
  | Sarah | 211 ms | 251 ms | 245 ms |
  | Kore | 167 ms | 200 ms | 196 ms |
  | Nova | 207 ms | 274 ms | 271 ms |
  | Michael | 193 ms | 233 ms | 228 ms |
  | Fenrir | 160 ms | 193 ms | 188 ms |
  | Puck | 162 ms | 195 ms | 188 ms |
  | Echo | 200 ms | 239 ms | 234 ms |
  | Emma | 195 ms | 233 ms | 228 ms |
  | Isabella | 206 ms | 253 ms | 246 ms |
  | George | 201 ms | 255 ms | 248 ms |
  | Fable | 179 ms | 235 ms | 227 ms |
  | Lewis | 207 ms | 261 ms | 254 ms |

- **Measure**: `cargo run --release -p outloud-engine --bin bench -- latency models 100` prints p50 and p95 per voice. Set `OUTLOUD_OUTPUT_DEVICE=BlackHole` to measure against a silent virtual device.
- **Quality**: every voice scores 3.7 to 4.2 on DNSMOS P.808 (a predicted 1 to 5 listener rating) over 20 sentences; see [bench/results/quality.md](bench/results/quality.md). The other proofs are in the same folder: [no network](bench/results/no-network.md), [frames and idle CPU](bench/results/ui-performance.md), [capture by app](bench/results/capture-macos.md).
</details>

## Privacy

Out loud keeps two files in your user data folder (`~/Library/Application Support/ca.mashu.outloud` on a Mac, `%APPDATA%\ca.mashu.outloud` on Windows): your settings and the last 2,000 timings shown in **Settings > Speed & privacy**. Selected text is read, spoken and forgotten. It is never written to disk and never leaves the computer.

## Licence

GPL-3.0-or-later, see [LICENSE](LICENSE). Out loud bundles espeak-ng (GPL-3.0) for pronunciation, the Kokoro-82M voices (Apache-2.0) and the Supertonic 3 voices (MIT); each model's licence ships next to it in `models/`.
