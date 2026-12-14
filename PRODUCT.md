# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Tauri desktop shell for macOS and Windows; the UI is a SvelteKit web view.)

## Users

People who read a lot on screen and want to hear it: students working through course notes, PDFs and problem sets, and anyone who listens instead of reads to rest their eyes or keep focus. They are mid-task in another app (a browser, a PDF, a code editor, Word) when they reach for it. Inferred from the brief: the owner is an engineering student, so technical text with units and equations is a first-class case.

## Product Purpose

Highlight text anywhere, press one shortcut, and hear it read in a natural voice right away. Success is that it feels instant (first word under 150 ms for the default voice), never leaves the machine, and reads technical text the way a person would ("1.53 m/s" as "metres per second").

## Positioning

Fully local neural voices with streaming playback, so speech starts before the passage has finished rendering, plus a context-aware reading layer for units, maths, dates and money. No account, no cloud, no network after install.

## Operating Context

- Lives in the menu bar (macOS) or tray (Windows); the main window is opened rarely, for setup and voice choice.
- The everyday surface is the floating player that appears over whatever app is in front while reading, and must never take focus.
- Triggered by a global shortcut (default Command/Ctrl+Shift+Space) or the tray menu.

## Capabilities and Constraints

- 25 voices across two engines: Studio (Kokoro, most natural, about 170 ms to first word) and Swift (Supertonic, about 120 ms). American and British accents, female and male.
- Speed 0.5x to 2x, a live preview per voice, pause, stop, four themes.
- Text capture through accessibility APIs; clipboard fallback restores the clipboard exactly.
- macOS needs Accessibility permission; the UI must guide that.
- Undecided: whether the app ships signed. Treat the build as unsigned.

## Brand Commitments

- Name is "Out loud", sentence case. Logo: a filled speech bubble with a waveform (`assets/logo.svg`).
- Canadian spelling, sentence case, no emoji, no hype words.

## Evidence on Hand

Measured latency numbers from `bench` (see bench/results once written). No users, testimonials or press exist; none may be invented.

## Product Principles

1. Speed is the feature: nothing in the UI may delay or obscure the first word.
2. Stay out of the way: the player floats, never steals focus, and leaves when reading ends.
3. Say it right: technical text is read the way a person would read it aloud.
4. Local means local: no network, no account, nothing to sign in to.

## Accessibility & Inclusion

Used by people who prefer listening, including people with low vision, dyslexia or reading fatigue. Keyboard operable throughout, visible focus, reduced-motion respected, contrast at WCAG AA or better.
