<script lang="ts">
  import { onMount } from "svelte";
  import { fly, fade } from "svelte/transition";
  import { api, keycaps, onReader, onSettings, percentile, type Settings, type Theme, type Timing, type UiState } from "$lib/api";
  import { Playhead } from "$lib/playhead";
  import Orb from "$lib/Orb.svelte";
  import VoiceGrid from "$lib/VoiceGrid.svelte";
  import ShortcutRecorder from "$lib/ShortcutRecorder.svelte";

  const SAMPLE =
    "Out loud reads whatever you highlight, in any app, the moment you press the shortcut. " +
    "Everything happens on this computer: the voices are neural models that run locally, so nothing you select ever leaves your machine.";

  const THEMES: { id: Theme; name: string; note: string }[] = [
    { id: "aurora", name: "Aurora", note: "Violet night, cyan light" },
    { id: "ember", name: "Ember", note: "Coals and rosé" },
    { id: "lagoon", name: "Lagoon", note: "Deep water, lime glow" },
    { id: "paper", name: "Paper", note: "Warm daylight" },
  ];

  let ui = $state<UiState | null>(null);
  let tab = $state<"voices" | "listening" | "look" | "speed">("voices");
  let tryText = $state(SAMPLE);
  let speaking = $state(false);
  let paused = $state(false);
  let previewing = $state<string | null>(null);
  let timings = $state<Timing[]>([]);
  let lastMs = $state<number | null>(null);
  let toast = $state<string | null>(null);
  const playhead = new Playhead();

  const settings = $derived(ui?.settings);
  const voice = $derived(ui?.voices.find((v) => v.id === settings?.voice));
  const p50 = $derived(percentile(timings.map((t) => t.firstAudioMs), 0.5));
  const p95 = $derived(percentile(timings.map((t) => t.firstAudioMs), 0.95));

  async function save(patch: Partial<Settings>): Promise<string | null> {
    if (!ui) return null;
    try {
      ui.settings = await api.update({ ...ui.settings, ...patch });
      return null;
    } catch (e) {
      return String(e);
    }
  }

  async function refreshTimings() {
    timings = (await api.timings()).reverse();
  }

  function flash(msg: string) {
    toast = msg;
    setTimeout(() => (toast = null), 2400);
  }

  onMount(() => {
    let poll: ReturnType<typeof setInterval> | undefined;
    const unlisten: Promise<() => void>[] = [];
    (async () => {
      ui = await api.state();
      document.documentElement.dataset.theme = ui.settings.theme;
      if (!ui.settings.onboarded) save({ onboarded: true });
      refreshTimings();
      if (!ui.trusted) {
        poll = setInterval(async () => {
          const s = await api.state();
          if (s.trusted && ui) {
            ui.trusted = true;
            clearInterval(poll);
            flash("Accessibility access granted");
          }
        }, 1500);
      }
    })();
    unlisten.push(
      onReader((e) => {
        playhead.apply(e);
        if (e.kind === "started") speaking = true;
        if (e.kind === "paused") paused = e.paused;
        if (e.kind === "finished") {
          speaking = false;
          paused = false;
          previewing = null;
        }
        if (e.kind === "timing") {
          lastMs = e.firstAudioMs;
          refreshTimings();
        }
        if (e.kind === "error") flash(e.message);
      }),
      onSettings((s) => {
        if (ui) ui.settings = s;
        document.documentElement.dataset.theme = s.theme;
      }),
    );
    return () => {
      clearInterval(poll);
      unlisten.forEach((u) => u.then((f) => f()));
    };
  });

  $effect(() => {
    if (settings) document.documentElement.dataset.theme = settings.theme;
  });

  async function readTry() {
    if (speaking) return api.stop();
    if (tryText.trim()) await api.speak(tryText);
  }

  async function preview(id: string) {
    if (previewing === id) {
      previewing = null;
      return api.stop();
    }
    previewing = id;
    await api.preview(id);
  }
</script>

<div class="app">
  <div class="sky" aria-hidden="true"><span class="b1"></span><span class="b2"></span><span class="b3"></span></div>
  <header data-tauri-drag-region>
    <span class="brand" data-tauri-drag-region>Out loud</span>
    {#if ui}
      <span class="status" class:live={speaking} data-tauri-drag-region>
        <i></i>{speaking ? (paused ? "Paused" : "Reading") : ui.trusted ? "Ready" : "Needs access"}
      </span>
    {/if}
  </header>

  {#if ui && settings}
    <main in:fade={{ duration: 400 }}>
      <section class="hero">
        <div class="orb-wrap">
          <Orb size={250} level={() => playhead.level()} theme={settings.theme} active={speaking} />
        </div>
        <h1>Out <em>loud</em></h1>
        <p class="lede">Highlight text in any app, then press</p>
        <div class="caps">
          {#each keycaps(settings.hotkey, ui.platform) as k, i (i)}
            <kbd style:animation-delay="{120 + i * 70}ms">{k}</kbd>
          {/each}
        </div>
        <p class="sub">
          {speaking ? `${voice?.name} is reading` : `Reads with ${voice?.name}`}{#if lastMs !== null}<span class="dot">·</span>first word in
            <strong>{Math.round(lastMs)} ms</strong>{/if}
        </p>

        {#if !ui.trusted && ui.platform === "macos"}
          <div class="access" in:fly={{ y: 12 }}>
            <p><strong>One permission.</strong> macOS asks before any app can read your selection.</p>
            <div class="row">
              <button class="primary" onclick={() => api.requestAccess()}>Allow access</button>
              <button class="ghost" onclick={() => api.openAccessSettings()}>Open settings</button>
            </div>
          </div>
        {/if}

        <div class="try">
          <label for="try" class="sr-only">Text to read</label>
          <textarea id="try" bind:value={tryText} rows="4" spellcheck="false"></textarea>
          <div class="try-bar">
            <span>Or select any part of this and press the shortcut.</span>
            <div class="row">
              {#if speaking}
                <button class="ghost" onclick={() => api.togglePause()}>{paused ? "Resume" : "Pause"}</button>
              {/if}
              <button class="primary" onclick={readTry}>{speaking ? "Stop" : "Read this"}</button>
            </div>
          </div>
        </div>
      </section>

      <section class="panel">
        <div class="tabs" role="tablist" aria-label="Settings">
          {#each [["voices", "Voices"], ["listening", "Listening"], ["look", "Look"], ["speed", "Speed & privacy"]] as [id, label] (id)}
            <button role="tab" aria-selected={tab === id} class:on={tab === id} onclick={() => (tab = id as typeof tab)}>{label}</button>
          {/each}
        </div>

        <div class="tabbody">
          {#key tab}
            <div class="pane" in:fly={{ y: 10, duration: 320, delay: 60 }} out:fade={{ duration: 80 }}>
              {#if tab === "voices"}
                <p class="hint"><strong>Studio</strong> voices are the most natural. <strong>Swift</strong> voices start speaking fastest.</p>
                <VoiceGrid
                  voices={ui.voices}
                  selected={settings.voice}
                  playing={previewing}
                  onselect={(id) => save({ voice: id })}
                  onpreview={preview}
                />
              {:else if tab === "listening"}
                <div class="field">
                  <div class="label">
                    <span>Speaking rate</span><span class="val">{settings.speed.toFixed(2)}×</span>
                  </div>
                  <input
                    type="range" min="0.5" max="2" step="0.05" value={settings.speed}
                    aria-label="Speaking rate"
                    onchange={(e) => save({ speed: Number(e.currentTarget.value) })}
                    style:--fill="{((settings.speed - 0.5) / 1.5) * 100}%"
                  />
                  <div class="ticks"><span>Slow</span><span>Natural</span><span>Fast</span></div>
                </div>
                <div class="field">
                  <div class="label"><span>Shortcut</span></div>
                  <p class="hint">Press it to read the selection. Press it again to stop.</p>
                  <ShortcutRecorder hotkey={settings.hotkey} platform={ui.platform} onchange={(h) => save({ hotkey: h })} />
                </div>
                <div class="field switch-row">
                  <div>
                    <div class="label"><span>Floating player</span></div>
                    <p class="hint">Shows the words as they're read, with pause and stop.</p>
                  </div>
                  <button
                    class="switch" role="switch" aria-checked={settings.showOverlay} aria-label="Floating player"
                    onclick={() => save({ showOverlay: !settings.showOverlay })}
                  ><i></i></button>
                </div>
              {:else if tab === "look"}
                <div class="themes">
                  {#each THEMES as t (t.id)}
                    <button class="theme" data-theme={t.id} class:on={settings.theme === t.id} aria-pressed={settings.theme === t.id} onclick={() => save({ theme: t.id })}>
                      <span class="swatch"><i></i><i></i><i></i></span>
                      <span class="tname">{t.name}</span>
                      <span class="tnote">{t.note}</span>
                    </button>
                  {/each}
                </div>
              {:else}
                <div class="stats">
                  <div class="stat"><span class="num">{timings.length ? Math.round(p50) : "–"}<small>ms</small></span><span>median to first word</span></div>
                  <div class="stat"><span class="num">{timings.length ? Math.round(p95) : "–"}<small>ms</small></span><span>95th percentile</span></div>
                  <div class="stat"><span class="num">{timings.length}</span><span>reads measured</span></div>
                </div>
                <div class="spark" aria-label="Recent time to first word">
                  {#each timings.slice(-40) as t, i (i)}
                    <i style:height="{Math.min(100, (t.firstAudioMs / 400) * 100)}%" title="{Math.round(t.firstAudioMs)} ms"></i>
                  {/each}
                </div>
                <p class="hint">Measured from the shortcut press to the first sample reaching your speakers, on this computer.</p>
                <div class="privacy">
                  <h3>Everything stays here</h3>
                  <p>The voices are neural models that run on your processor. Out loud has no account, no analytics and makes no network requests. Selections are read, spoken and forgotten; only your settings and these timings are saved.</p>
                </div>
                <p class="ver">Version {ui.version} · Kokoro-82M and Supertonic 3 voices · GPL-3.0</p>
              {/if}
            </div>
          {/key}
        </div>
      </section>
    </main>
  {/if}

  {#if toast}
    <div class="toast" role="status" in:fly={{ y: 20 }} out:fade>{toast}</div>
  {/if}
</div>

<style>
  .app {
    position: relative;
    height: 100vh;
    overflow: hidden;
    background: var(--bg);
    transition: background 0.6s var(--ease-out);
  }
  .sky {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }
  .sky span {
    position: absolute;
    border-radius: 50%;
    filter: blur(90px);
    opacity: 0.32;
    will-change: transform;
  }
  .b1 { width: 560px; height: 560px; background: var(--a1); left: -160px; top: -200px; animation: drift1 26s ease-in-out infinite alternate; }
  .b2 { width: 480px; height: 480px; background: var(--a2); right: -140px; top: 140px; animation: drift2 31s ease-in-out infinite alternate; opacity: 0.22; }
  .b3 { width: 420px; height: 420px; background: var(--a3); left: 30%; bottom: -260px; animation: drift3 37s ease-in-out infinite alternate; opacity: 0.16; }
  @keyframes drift1 { to { transform: translate(140px, 90px) scale(1.15); } }
  @keyframes drift2 { to { transform: translate(-120px, -60px) scale(0.9); } }
  @keyframes drift3 { to { transform: translate(90px, -80px) scale(1.2); } }

  header {
    position: relative;
    z-index: 2;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 18px 0 86px;
  }
  .brand {
    font-size: 12.5px;
    color: var(--muted);
    letter-spacing: 0.02em;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: 999px;
  }
  .status i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--a3);
    box-shadow: 0 0 10px var(--a3);
  }
  .status.live i {
    background: var(--a2);
    animation: blink 1s ease-in-out infinite;
  }
  @keyframes blink { 50% { opacity: 0.35; } }

  main {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(360px, 0.92fr) 1.08fr;
    gap: 18px;
    height: calc(100vh - 44px);
    padding: 4px 18px 18px;
  }

  .hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 8px 0;
  }
  .orb-wrap {
    margin-top: -8px;
    animation: rise 0.9s var(--ease-out) both;
  }
  h1 {
    font-family: var(--font-display);
    font-weight: 400;
    font-size: 64px;
    line-height: 0.95;
    margin: -38px 0 10px;
    letter-spacing: -0.01em;
    animation: rise 0.9s 0.08s var(--ease-out) both;
  }
  h1 em {
    color: var(--a2);
  }
  .lede {
    margin: 0 0 10px;
    color: var(--muted);
    font-size: 14.5px;
    animation: rise 0.9s 0.14s var(--ease-out) both;
  }
  .caps {
    display: flex;
    gap: 7px;
  }
  .caps kbd {
    font-family: var(--font-mono);
    font-size: 15px;
    min-width: 44px;
    padding: 9px 13px;
    border-radius: 11px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-bottom-width: 3px;
    box-shadow: 0 10px 30px -14px var(--glow);
    animation: key 0.6s var(--ease-spring) both;
  }
  @keyframes key { from { opacity: 0; transform: translateY(10px) scale(0.9); } }
  @keyframes rise { from { opacity: 0; transform: translateY(14px); } }
  .sub {
    color: var(--faint);
    font-size: 12.5px;
    margin: 14px 0 0;
  }
  .sub strong {
    color: var(--text);
    font-family: var(--font-mono);
    font-weight: 500;
  }
  .dot {
    margin: 0 6px;
  }
  .access {
    margin-top: 16px;
    padding: 14px 16px;
    border-radius: 16px;
    border: 1px solid color-mix(in srgb, var(--a1) 50%, transparent);
    background: color-mix(in srgb, var(--a1) 10%, transparent);
    text-align: left;
    width: 100%;
  }
  .access p {
    margin: 0 0 10px;
    font-size: 13px;
    color: var(--muted);
  }
  .access strong {
    color: var(--text);
  }
  .try {
    margin-top: auto;
    width: 100%;
    border-radius: var(--radius);
    background: var(--surface);
    border: 1px solid var(--border);
    padding: 12px;
    text-align: left;
    backdrop-filter: blur(20px);
  }
  textarea {
    width: 100%;
    resize: none;
    border: 0;
    background: transparent;
    font-size: 14px;
    line-height: 1.55;
    color: var(--text);
    outline: none;
    user-select: text;
    -webkit-user-select: text;
  }
  textarea::selection {
    background: color-mix(in srgb, var(--a2) 35%, transparent);
  }
  .try-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 12px;
    color: var(--faint);
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .primary,
  .ghost {
    border-radius: 999px;
    padding: 8px 16px;
    font-size: 13px;
    font-weight: 550;
    transition: transform 0.25s var(--ease-spring), box-shadow 0.3s, background 0.2s;
  }
  .primary {
    border: 0;
    background: var(--text);
    color: var(--bg);
  }
  .primary:hover {
    transform: translateY(-1px);
    box-shadow: 0 10px 24px -10px var(--glow);
  }
  .ghost {
    border: 1px solid var(--border-strong);
    background: transparent;
  }

  .panel {
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-radius: 26px;
    background: var(--surface-strong);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
    backdrop-filter: blur(30px) saturate(1.3);
    animation: rise 0.8s 0.1s var(--ease-out) both;
  }
  .tabs {
    display: flex;
    gap: 4px;
    padding: 10px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    border: 0;
    background: transparent;
    color: var(--muted);
    padding: 8px 14px;
    border-radius: 12px;
    font-size: 13px;
    transition: color 0.2s, background 0.3s;
  }
  .tabs button:hover {
    color: var(--text);
  }
  .tabs button.on {
    background: var(--surface-2);
    color: var(--text);
  }
  .tabbody {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 16px 18px 20px;
  }
  .hint {
    color: var(--muted);
    font-size: 12.5px;
    margin: 0 0 12px;
    line-height: 1.45;
  }
  .hint strong {
    color: var(--text);
    font-weight: 600;
  }
  .field {
    padding: 16px 0;
    border-bottom: 1px solid var(--border);
  }
  .field:first-child {
    padding-top: 2px;
  }
  .label {
    display: flex;
    justify-content: space-between;
    font-weight: 560;
    margin-bottom: 8px;
  }
  .val {
    font-family: var(--font-mono);
    color: var(--a2);
  }
  input[type="range"] {
    -webkit-appearance: none;
    appearance: none;
    width: 100%;
    height: 6px;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--a2) var(--fill), var(--surface-2) var(--fill));
  }
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: var(--text);
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--a2) 35%, transparent);
    transition: transform 0.2s var(--ease-spring);
  }
  input[type="range"]::-webkit-slider-thumb:hover {
    transform: scale(1.15);
  }
  .ticks {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--faint);
    margin-top: 8px;
  }
  .switch-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 20px;
  }
  .switch-row .hint {
    margin: 0;
  }
  .switch {
    flex: none;
    width: 46px;
    height: 26px;
    border-radius: 99px;
    border: 1px solid var(--border-strong);
    background: var(--surface-2);
    position: relative;
    transition: background 0.3s;
  }
  .switch i {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--muted);
    transition: transform 0.35s var(--ease-spring), background 0.3s;
  }
  .switch[aria-checked="true"] {
    background: var(--a2);
  }
  .switch[aria-checked="true"] i {
    transform: translateX(20px);
    background: var(--on-accent);
  }
  .themes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }
  .theme {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 14px;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    text-align: left;
    transition: transform 0.35s var(--ease-spring), box-shadow 0.3s;
  }
  .theme:hover {
    transform: translateY(-3px);
  }
  .theme.on {
    box-shadow: 0 0 0 2px var(--a2), 0 14px 36px -14px var(--glow);
  }
  .swatch {
    display: flex;
    margin-bottom: 12px;
  }
  .swatch i {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 2px solid var(--bg);
    margin-right: -9px;
  }
  .swatch i:nth-child(1) { background: var(--a1); }
  .swatch i:nth-child(2) { background: var(--a2); }
  .swatch i:nth-child(3) { background: var(--a3); }
  .tname {
    font-family: var(--font-display);
    font-size: 24px;
  }
  .tnote {
    font-size: 12px;
    color: var(--muted);
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
    margin-bottom: 14px;
  }
  .stat {
    padding: 14px;
    border-radius: 16px;
    background: var(--surface);
    border: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
    color: var(--muted);
  }
  .num {
    font-family: var(--font-display);
    font-size: 40px;
    line-height: 1;
    color: var(--text);
  }
  .num small {
    font-family: var(--font-ui);
    font-size: 13px;
    color: var(--muted);
    margin-left: 3px;
  }
  .spark {
    display: flex;
    align-items: flex-end;
    gap: 3px;
    height: 64px;
    margin-bottom: 10px;
  }
  .spark i {
    flex: 1;
    min-height: 3px;
    border-radius: 3px 3px 1px 1px;
    background: var(--a2);
    opacity: 0.75;
    animation: grow 0.6s var(--ease-out) both;
    transform-origin: bottom;
  }
  @keyframes grow { from { transform: scaleY(0); } }
  .privacy {
    margin-top: 18px;
    padding: 16px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
  }
  .privacy h3 {
    font-family: var(--font-display);
    font-weight: 400;
    font-size: 24px;
    margin: 0 0 6px;
  }
  .privacy p {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.5;
  }
  .ver {
    margin-top: 14px;
    font-size: 11.5px;
    color: var(--faint);
  }
  .toast {
    position: fixed;
    bottom: 22px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 10;
    padding: 10px 18px;
    border-radius: 999px;
    background: var(--text);
    color: var(--bg);
    font-size: 13px;
    box-shadow: var(--shadow);
  }
</style>
