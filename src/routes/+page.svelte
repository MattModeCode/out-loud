<script lang="ts">
  import { onMount } from "svelte";
  import SettingsIcon from "@tabler/icons-svelte/icons/settings";
  import Palette from "@tabler/icons-svelte/icons/palette";
  import Pencil from "@tabler/icons-svelte/icons/pencil";
  import Book from "@tabler/icons-svelte/icons/book";
  import Trash from "@tabler/icons-svelte/icons/trash";
  import Undo from "@tabler/icons-svelte/icons/arrow-back-up";
  import Play from "@tabler/icons-svelte/icons/player-play-filled";
  import Pause from "@tabler/icons-svelte/icons/player-pause-filled";
  import Stop from "@tabler/icons-svelte/icons/player-stop-filled";
  import Speed from "@tabler/icons-svelte/icons/gauge";
  import Chevron from "@tabler/icons-svelte/icons/chevron-down";
  import { api, keycaps, onReader, onSettings, type Settings, type Timing, type UiState } from "$lib/api";
  import { Playhead } from "$lib/playhead";
  import Orb from "$lib/Orb.svelte";
  import VoiceGrid from "$lib/VoiceGrid.svelte";
  import Preferences from "$lib/Preferences.svelte";
  import Waveform from "$lib/Waveform.svelte";

  const sample = "The lake was so still that the mountains seemed to float. Across the water, a single window glowed among the pines.\n\nThen a loon called, and the whole sky rippled.";
  const playhead = new Playhead();
  let ui = $state<UiState>();
  let preferences = $state<Preferences>();
  let text = $state(sample);
  let cleared = $state("");
  let editor = $state<HTMLTextAreaElement>();
  let speaking = $state(false);
  let transport = $state<HTMLButtonElement>();
  let stopButton = $state<HTMLButtonElement>();
  let paused = $state(false);
  let playingVoice = $state("");
  let previewing = $state<string | null>(null);
  let timings = $state<Timing[]>([]);
  let toast = $state("");
  let error = $state("");
  let toastTimer: ReturnType<typeof setTimeout>;
  const words = $derived(text.trim() ? text.trim().split(/\s+/).length : 0);
  const action = $derived(text ? "Clear text" : cleared ? "Undo clear" : "Restore sample");
  const settings = $derived(ui?.settings);
  const voice = $derived(ui?.voices.find(v => v.id === (speaking ? playingVoice : settings?.voice)));
  const needsAccess = $derived(ui?.platform === "macos" && !ui.trusted);

  function flash(message: string) {
    clearTimeout(toastTimer);
    toast = message;
    toastTimer = setTimeout(() => toast = "", 4000);
  }

  async function save(patch: Partial<Settings>): Promise<string | null> {
    if (!ui) return null;
    try {
      ui.settings = await api.update({ ...ui.settings, ...patch });
      return null;
    } catch (e) {
      flash(String(e));
      return String(e);
    }
  }

  async function refreshTimings() {
    timings = (await api.timings()).reverse();
  }

  onMount(() => {
    let poll: ReturnType<typeof setInterval>;
    const unlisten: Promise<() => void>[] = [];
    let disposed = false;
    async function start() {
      const state = await api.state();
      if (disposed) return;
      ui = state;
      if (!state.settings.onboarded) save({ onboarded: true });
      refreshTimings().catch(e => flash(String(e)));
      if (needsAccess) {
        poll = setInterval(async () => {
          if ((await api.state().catch(() => null))?.trusted && ui) {
            clearInterval(poll);
            ui.trusted = true;
            flash("Accessibility access granted");
          }
        }, 1500);
      }
      unlisten.push(
        onReader(e => {
          if (e.kind === "error") {
            flash(e.message);
            // A warm-up can fail without interrupting another voice.
            if (!speaking) previewing = null;
            return;
          }
          if (e.kind !== "started" && e.generation !== playhead.generation) return;
          playhead.apply(e);
          // Before the first buffer the engine can cancel without a finished event.
          if (e.kind === "finished" && document.activeElement === stopButton) transport?.focus();
          speaking = playhead.active && playhead.chunkIndex >= 0;
          paused = playhead.paused;
          if (e.kind === "started") {
            playingVoice = e.voiceId;
            if (previewing !== e.voiceId) previewing = null;
          }
          if (e.kind === "finished") previewing = null;
          if (e.kind === "timing") refreshTimings().catch(e => flash(String(e)));
        }),
        onSettings(s => { if (ui) ui.settings = s; }),
      );
    }
    start().catch(() => error = "Open Out loud in the desktop app to connect to your local voices.");
    return () => {
      disposed = true;
      clearInterval(poll);
      clearTimeout(toastTimer);
      unlisten.forEach(u => u.then(f => f()));
    };
  });

  $effect(() => {
    if (settings) document.documentElement.dataset.theme = settings.theme;
  });

  async function preview(id: string) {
    if (previewing === id) {
      previewing = null;
      return api.stop().catch(e => flash(String(e)));
    }
    previewing = id;
    try { await api.preview(id); }
    catch (e) { previewing = null; flash(String(e)); }
  }

  async function toggleReading() {
    if (speaking) return api.togglePause();
    previewing = null;
    try { await api.speak(text); }
    catch (e) { flash(String(e)); }
  }

  function clearOrRestore() {
    if (text) {
      cleared = text;
      text = "";
    } else {
      text = cleared || sample;
      cleared = "";
    }
    editor?.focus();
  }
</script>

<div class="shell" class:mac={ui?.platform === "macos"}>
  <header data-tauri-drag-region>
    <div class="brand" data-tauri-drag-region>
      <svg width="30" height="30" viewBox="210 180 640 664" aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="55">
        <path d="M300 330h120M300 694h120M360 330v364M520 420a130 130 0 0 1 0 184M600 344a230 230 0 0 1 0 336M680 268a330 330 0 0 1 0 488"/>
      </svg>
      Out loud
    </div>
    {#if ui}
      <span class="status" role="status" class:live={speaking && !paused} class:blocked={needsAccess && !speaking}>
        <i></i>{speaking ? (paused ? "Paused" : previewing ? "Previewing" : "Reading") : needsAccess ? "Needs access" : "Ready"}
      </span>
      <button class="icon" aria-label="Change appearance" title="Appearance" onclick={() => preferences?.open("Appearance")}><Palette size={21} /></button>
      <button class="icon" aria-label="Settings" title="Settings" onclick={() => preferences?.open()}><SettingsIcon size={21} /></button>
    {/if}
  </header>

  {#if ui && settings}
    <main>
      <section class="scene">
        <div class="art" aria-hidden="true"></div>
        <h1>Listen <em>anywhere</em></h1>
        {#if needsAccess}
          <p>Allow Accessibility access to read selected text.</p>
          <div class="permission">
            <button class="primary" onclick={() => api.requestAccess()}>Allow access</button>
            <button onclick={() => api.openAccessSettings()}>Open settings</button>
          </div>
        {:else}
          <p>Highlight text in any app, then press</p>
          <button class="shortcut" aria-label="Change shortcut, currently {settings.hotkey}" title="Change keyboard shortcut" onclick={() => preferences?.open()}>
            {#each keycaps(settings.hotkey, ui.platform) as key, i (i)}
              <kbd style:animation-delay="{i * 60}ms">{key}</kbd>
            {/each}
            <Pencil size={16} />
          </button>
        {/if}
      </section>

      <section class="panel reader" aria-label="Text reader">
        <div class="toolbar">
          <h2><Book size={22} />Reader</h2>
          <span class="count">{words} {words === 1 ? "word" : "words"}</span>
          <button class="icon" aria-label={action} title={action} onclick={clearOrRestore}>
            {#if text}<Trash size={18} />{:else}<Undo size={19} />{/if}
          </button>
        </div>
        <textarea aria-label="Text to read" bind:this={editor} bind:value={text} spellcheck="false"
          placeholder="Type or paste text here…" oninput={() => cleared = ""}></textarea>
        <div class="wave"><Waveform {playhead} active={speaking} {paused} /></div>
        <div class="transport">
          {#if voice}
            <div class="current" title={voice.blurb}>
              <Orb id={voice.id} />
              <div>
                <strong>{voice.name}</strong>
                <p>{speaking ? paused ? "Paused" : previewing ? "Previewing" : "Reading" : voice.accent + " · " + voice.gender}</p>
              </div>
            </div>
          {/if}
          {#if speaking}
            <button bind:this={stopButton} class="stop" aria-label="Stop" title="Stop" onclick={() => api.stop()}><Stop size={18} /></button>
          {:else}
            <label class="rate" title="Speaking rate">
              <Speed size={18} />{settings.speed}×<Chevron size={14} />
              <select aria-label="Speaking rate" value={settings.speed} onchange={e => save({ speed: Number(e.currentTarget.value) })}>
                {#each Array.from({ length: 31 }, (_, i) => (i + 10) / 20) as speed}
                  <option value={speed}>{speed}×</option>
                {/each}
              </select>
            </label>
          {/if}
          <button bind:this={transport} class="primary" disabled={!speaking && !words} onclick={toggleReading}>
            {#if !speaking}<Play size={17} />Read aloud
            {:else if paused}<Play size={17} />Resume
            {:else}<Pause size={17} />Pause{/if}
          </button>
        </div>
      </section>
      <VoiceGrid voices={ui.voices} selected={settings.voice} playing={previewing} onselect={id => save({ voice: id })} onpreview={preview} />
    </main>
    <Preferences {ui} {timings} {save} bind:this={preferences} />
  {:else}
    <p class="loading" role="status">{error || "Loading voices…"}</p>
  {/if}
  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
</div>

<style>
  .shell {
    --pad: clamp(18px, 2.1vw, 28px);
    --gap: clamp(16px, 2.4vh, 24px);
    --gutter: clamp(22px, 3vw, 44px);
    margin: auto;
    max-width: 1410px;
    padding: 0 var(--gutter) var(--gutter);
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header { display: flex; min-height: clamp(58px, 8.8vh, 78px); align-items: center; gap: 6px; margin-right: -7px; }
  .mac header { padding-left: max(0px, 84px - var(--gutter)); }
  .brand { display: flex; align-items: center; gap: 8px; font-size: 21px; font-weight: 620; letter-spacing: -.05em; margin-right: auto; }
  .brand svg { color: var(--accent); pointer-events: none; }
  .status { display: flex; align-items: center; gap: 8px; color: var(--muted); padding-right: 19px; margin-right: 6px; border-right: 1px solid var(--border); font-size: 13px; }
  .status i { width: 7px; height: 7px; background: var(--accent); border-radius: 50%; }
  .blocked i { background: #e7a555; }
  .live i { animation: pulse 1.4s ease-out infinite; }
  @keyframes pulse { to { box-shadow: 0 0 0 7px transparent; } from { box-shadow: 0 0 0 0 var(--accent); } }
  main {
    display: grid;
    flex: 1;
    min-height: 0;
    grid-template-columns: minmax(0, 1.35fr) minmax(350px, 1fr);
    grid-template-rows: clamp(178px, 28vh, 304px) minmax(325px, 1fr);
    gap: var(--gap);
  }
  .scene {
    grid-column: 1/-1;
    border-radius: 20px;
    position: relative;
    isolation: isolate;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: start;
    padding: 0 clamp(26px, 3.5vw, 52px);
    background: var(--sky);
    color: #f7fbf9;
    animation: enter .45s var(--ease);
  }
  .art, .scene::after {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
  }
  .art {
    z-index: -2;
    left: auto;
    height: 100%;
    aspect-ratio: 4.23;
    max-width: 100%;
    background: url(/aurora.webp) 73% center / cover;
    mask-image: linear-gradient(to right, transparent, black 32%);
    -webkit-mask-image: linear-gradient(to right, transparent, black 32%);
    filter: var(--art);
    transition: filter .5s;
    animation: settle 1.35s var(--ease);
  }
  .art::after {
    content: "";
    position: absolute;
    inset: 0;
    background: radial-gradient(ellipse at 78% 0, #8effc344, transparent 31%);
    mix-blend-mode: screen;
    animation: glow 7s ease-in-out infinite alternate;
  }
  @keyframes glow { from { opacity: .1; transform: translateX(-10%); } to { opacity: .9; transform: translateX(8%); } }
  @keyframes settle { from { transform: scale(1.044); } }
  .scene::after { content: ""; box-shadow: 0 0 0 1px #ffffff18 inset; }
  h1 { font: 400 clamp(46px, min(5.5vw, 7.7vh), 78px)/1 var(--font-display); letter-spacing: -.028em; }
  em { color: var(--accent); }
  :global([data-theme="paper"]) em { color: #ffe3b9; }
  .scene p { color: #e0e9f1; font-size: clamp(14px, 1.42vw, 17px); margin: 9px 0 14px; }
  .shortcut { gap: 7px; color: #c1cdda; flex-wrap: wrap; }
  .scene .shortcut:hover { color: white; }
  .permission button:not(.primary):hover { color: white; text-decoration: underline; }
  .shortcut:focus-visible { outline-color: white; }
  .shortcut :global(svg) { margin-left: 5px; }
  kbd { background: #ffffff14; border-color: #ffffff40; min-width: 36px; padding: 5px 11px; font-size: 15px; color: white; animation: enter .4s var(--ease) backwards; transition: background .25s; }
  .shortcut:hover kbd { background: #ffffff25; }
  .permission { display: flex; gap: 18px; }
  .permission .primary { min-height: 36px; padding: 0 15px; }
  .reader { animation: enter .45s var(--ease) .06s backwards; }
  .toolbar { padding-right: calc(var(--pad) - 7px); }
  .count { color: var(--muted); font-size: 12px; }
  textarea {
    background: transparent;
    border: 0;
    padding: 6px 4px;
    margin: 0 calc(var(--pad) - 4px);
    flex: 1;
    min-height: 0;
    resize: none;
    border-radius: 8px;
    font-size: clamp(16px, min(1.65vw, 2.5vh), 21px);
    line-height: 1.65;
    letter-spacing: -.01em;
    user-select: text;
    -webkit-user-select: text;
    color: color-mix(in srgb, var(--text) 88%, var(--muted));
  }
  textarea::placeholder { color: var(--muted); }
  .wave { margin: 12px var(--pad) 19px; }
  .transport {
    display: flex;
    gap: 14px;
    align-items: center;
    border-top: 1px solid var(--border);
    padding: clamp(15px, 2.6vh, 25px) var(--pad);
  }
  .current { display: flex; align-items: center; margin-right: auto; gap: 11px; }
  .current strong { font-weight: 580; font-size: 15px; }
  .current p { font-size: 12px; color: var(--muted); }
  .stop, .rate { min-height: 38px; border-radius: 24px; border: 1px solid var(--line); }
  .stop { width: 38px; }
  .rate { display: flex; position: relative; align-items: center; gap: 6px; padding: 0 12px; font-size: 13px; font-weight: 550; }
  .rate:focus-within { outline: 2px solid var(--accent); }
  .rate:hover, .stop:hover { background: var(--raised); }
  .rate select { position: absolute; inset: 0; width: 100%; opacity: 0; }
  .toast, .loading { margin: auto; color: var(--muted); }
  .toast { position: fixed; inset: auto 0 25px; background: var(--raised); padding: 12px 18px; color: var(--text); border-radius: 12px; max-width: 90vw; width: fit-content; animation: enter .25s var(--ease); }
  @media (max-width: 970px), (max-height: 675px) {
    .transport { gap: 9px; }
    .transport .primary { padding: 0 15px; }
    .wave { margin-top: 6px; margin-bottom: 10px; }
    .scene p { margin: 6px 0 10px; }
  }
  @media (min-width: 761px) and (max-height: 590px) { .shell { height: 610px; } }
  @media (max-width: 760px) {
    .shell { --gutter: 15px; height: auto; max-width: 620px; }
    main { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto 390px 460px; }
    .scene { min-height: 185px; padding: 20px; }
    .art { background-position: 66% 55%; mask-image: none; -webkit-mask-image: none; }
    .scene::before { content: ""; position: absolute; inset: 0; background: linear-gradient(90deg, #041321ec, #041321aa 50%, #04132144 69%, transparent); z-index: -1; }
    .scene p { max-width: 180px; }
    h1 { font-size: clamp(35px, 8vw, 44px); }
    .mac header { padding-left: 0; }
    .transport { gap: 7px; flex-wrap: wrap; }
    .transport .primary { font-size: 13px; padding: 0 13px; gap: 5px; }
    .rate { padding: 0 8px; gap: 3px; }
    .status { margin-right: 0; padding-right: 10px; font-size: 12px; }
    .current { gap: 6px; }
    .current p { display: none; }
    .current strong { font-size: 13px; }
    .brand { font-size: 18px; gap: 4px; }
  }
  @media (max-width: 415px) {
    .current :global(span), .rate :global(svg:first-child) { display: none; }
    .reader { --pad: 14px; }
    header { gap: 1px; }
  }
</style>
