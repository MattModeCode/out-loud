<div align="center">
  <img src="assets/logo.svg" alt="Out loud" width="96" height="96"><h1>Out loud</h1>
  <p>Highlight text in any app, press one shortcut, and hear it read in a natural voice that runs entirely on your computer.</p>
</div>

## How it works

1. **Highlight text.** Select a paragraph in a browser, a PDF, your editor, Word or anywhere else.
2. **Press the shortcut.** **Cmd+Shift+Space** on a Mac, **Ctrl+Shift+Space** on Windows. Press it again to stop.
3. **Listen.** The first word plays in about a fifth of a second, and the floating player shows each line as it is read, with **Pause** and **Stop**.

<img src="assets/readme/reading.gif" alt="Floating player reading the sample passage, with the word being spoken highlighted as it moves along the line, a progress bar, and pause and stop buttons" width="100%">

*The floating player during a real read, recorded from the installed app.*

## What you get

| Feature | Details |
|---|---|
| **Starts straight away** | Speech is rendered a few words at a time and streamed, so the first word plays before the rest of the passage exists. Measured times are in [Speed](#speed) below. |
| **One local voice** | **Heart**, from Kokoro-82M: a warm American female voice. |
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

The installers are large because the voice model ships inside them; nothing is downloaded later.

Build from source (Rust stable, Node 22 or newer):

```sh
npm install
npm run models        # downloads the voice model into models/ and trims it to Heart
npm run tauri build   # writes the app and installer under target/release/bundle
```

## Speed

Time from the selected text reaching the reader to the first sound reaching the output device, 100 reads per voice on an M5 Pro MacBook Pro, from `bench latency`. Reading the selection adds 1–45 ms before that in most apps, and up to about 70 ms where the clipboard fallback is used ([capture results](bench/results/capture-macos.md)). The app shows your own end-to-end times, shortcut press included, in **Settings > Speed & privacy**.

| Voice | First word, median | First word, 95th percentile |
|---|---|---|
| **Heart** | 185 ms | 244 ms |

The wall is the model run on the three-word opening chunk: synthesis is 97% of the median, and the stream and audio device add about 5 ms.

<details>
<summary>How the time is spent, and how to measure it yourself</summary>

- **Opening chunk**: the first one to three words are synthesized on their own, then each later chunk is rendered while the previous one plays.
- **The model stays warm**: it loads and renders a short warm-up line at startup; the audio device opens on first use and closes after 45 seconds of silence.
- **Measure**: `cargo run --release -p outloud-engine --bin bench -- latency models 100` prints p50 and p95. Set `OUTLOUD_OUTPUT_DEVICE=BlackHole` to measure against a silent virtual device.
- **Quality**: Heart scores 4.0 on DNSMOS P.808 (a predicted 1 to 5 listener rating) over 20 sentences; see [bench/results/quality.md](bench/results/quality.md). The other proofs are in the same folder: [no network](bench/results/no-network.md), [frames and idle CPU](bench/results/ui-performance.md), [capture by app](bench/results/capture-macos.md).
</details>

## Privacy

Out loud keeps two files in your user data folder (`~/Library/Application Support/ca.mashu.outloud` on a Mac, `%APPDATA%\ca.mashu.outloud` on Windows): your settings and the last 2,000 timings shown in **Settings > Speed & privacy**. Selected text is read, spoken and forgotten. It is never written to disk and never leaves the computer.

## Licence

GPL-3.0-or-later, see [LICENSE](LICENSE). Out loud bundles espeak-ng (GPL-3.0) for pronunciation and the Kokoro-82M Heart voice (Apache-2.0); the model's licence ships next to it in `models/`.
