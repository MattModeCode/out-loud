<script lang="ts">
  import X from "@tabler/icons-svelte/icons/x";
  import Check from "@tabler/icons-svelte/icons/check";
  import Shield from "@tabler/icons-svelte/icons/shield-check";
  import ShortcutRecorder from "./ShortcutRecorder.svelte";
  import { percentile, type Settings, type Theme, type Timing, type UiState } from "./api";

  let { ui, timings, save }: {
    ui: UiState;
    timings: Timing[];
    save: (patch: Partial<Settings>) => Promise<string | null>;
  } = $props();

  const pages = ["Listening", "Appearance", "Speed & privacy"] as const;
  const themes: Theme[] = ["aurora", "ember", "lagoon", "paper"];
  let dialog: HTMLDialogElement;
  let page = $state<typeof pages[number]>("Listening");
  let rate = $state<number>();
  const settings = $derived(ui.settings);
  const times = $derived(timings.map(t => t.firstAudioMs));

  export function open(section: typeof pages[number] = "Listening") {
    page = section;
    dialog.showModal();
  }
</script>

<dialog bind:this={dialog} aria-label="Settings" onclose={() => rate = undefined}>
  <header>
    <h2>Settings</h2>
    <button class="icon" aria-label="Close settings" onclick={() => dialog.close()}><X size={20} /></button>
  </header>
  <nav aria-label="Settings sections">
    {#each pages as tab}
      <button aria-pressed={page === tab} onclick={() => page = tab}>{tab}</button>
    {/each}
  </nav>
  {#key page}
    <section>
      {#if page === "Listening"}
        <h3>Keyboard shortcut</h3>
        <p>Press once to read selected text. Press again to stop.</p>
        <ShortcutRecorder hotkey={settings.hotkey} platform={ui.platform} onchange={hotkey => save({ hotkey })} />
        <hr />
        <h3>Speaking rate <output>{rate ?? settings.speed}×</output></h3>
        <input type="range" min="0.5" max="2" step="0.05" value={settings.speed} aria-label="Speaking rate"
          oninput={e => rate = e.currentTarget.valueAsNumber}
          onchange={async e => { await save({ speed: e.currentTarget.valueAsNumber }); rate = undefined; }} />
        <div class="ticks"><span>0.5×</span><span>2×</span></div>
        <hr />
        <div class="switch-row">
          <div><h3>Floating player</h3><p>Follow the words and control playback over other apps.</p></div>
          <button role="switch" aria-checked={settings.showOverlay} aria-label="Floating player"
            onclick={() => save({ showOverlay: !settings.showOverlay })}><i></i></button>
        </div>
      {:else if page === "Appearance"}
        <h3>Theme</h3>
        <p>Applies to the reader and floating player.</p>
        <div class="themes">
          {#each themes as theme}
            <button data-theme={theme} aria-pressed={theme === settings.theme} onclick={() => save({ theme })}>
              <span class="landscape"></span>
              <span class="caption">{theme}{#if theme === settings.theme}<Check size={18} />{/if}</span>
            </button>
          {/each}
        </div>
      {:else}
        <h3>Time to first sound</h3>
        <p>From pressing play or the shortcut to hearing the first word, across up to 50 recent reads.</p>
        <div class="stats">
          {#each [0.5, 0.95] as quantile}
            <span><strong>{times.length ? Math.round(percentile(times, quantile)) + " ms" : "–"}</strong>{quantile === .5 ? "Median" : "95th percentile"}</span>
          {/each}
          <span><strong>{times.length}</strong>Reads</span>
        </div>
        {#if times.length}
          <p>Latest read · {Math.round(times[times.length - 1])} ms</p>
          <div class="spark" aria-label="Recent timings">
            {#each times as ms}
              <i style:height="{100 * ms / Math.max(1, ...times)}%" title="{Math.round(ms)} ms"></i>
            {/each}
          </div>
        {:else}
          <p>Play a passage to see your first measurement.</p>
        {/if}
        <hr />
        <h3><Shield size={20} />On this device</h3>
        <p>Out loud reads text locally and never saves it. Only your settings and playback timings are stored. No account or internet connection is needed.</p>
        <p>Version {ui.version} · Kokoro-82M and Supertonic 3 · GPL-3.0</p>
      {/if}
    </section>
  {/key}
</dialog>

<style>
  dialog {
    width: min(500px, 94vw);
    max-height: 92vh;
    padding: 24px;
    border-radius: 22px;
    border: 1px solid var(--line);
    color: var(--text);
    background: var(--surface);
    box-shadow: 0 24px 100px #0005;
  }
  dialog[open], section { animation: enter .26s var(--ease); }
  dialog::backdrop { background: #030b18a6; backdrop-filter: blur(6px); }
  header, .switch-row, .ticks, .caption { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  h2 { font-size: 22px; }
  h3 { display: flex; gap: 8px; align-items: center; }
  nav { display: flex; background: var(--bg); border-radius: 12px; padding: 4px; margin: 20px 0 24px; }
  nav button { flex: 1 auto; padding: 8px 4px; font-size: 13px; color: var(--muted); }
  nav button[aria-pressed=true] { background: var(--raised); color: var(--text); }
  p { margin: 5px 0 14px; color: var(--muted); font-size: 13px; }
  .switch-row p { margin-bottom: 0; max-width: 310px; }
  hr { border: none; border-top: 1px solid var(--border); margin: 22px 0; }
  output { margin-left: auto; color: var(--accent); }
  input { width: 100%; margin: 15px 0 0; accent-color: var(--accent); cursor: pointer; }
  .ticks, .stats { font-size: 12px; color: var(--muted); }
  [role=switch] { flex: none; width: 44px; height: 26px; border-radius: 20px; background: var(--line); }
  [role=switch] i { width: 20px; height: 20px; border-radius: 50%; background: var(--text); transform: translateX(-9px); transition: transform .24s var(--ease); }
  [role=switch][aria-checked=true] { background: var(--accent); }
  [role=switch][aria-checked=true] i { transform: translateX(9px); background: var(--ink); }
  .themes { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  .themes button { display: block; border: 1px solid var(--line); overflow: hidden; border-radius: 13px; color: var(--text); background: var(--bg); text-transform: capitalize; }
  .themes button:focus-visible { outline-color: var(--text); outline-offset: -4px; }
  .themes button[aria-pressed=true] { border-color: var(--accent); color: var(--accent); }
  .landscape { display: block; height: 92px; background: url(/aurora.webp) 91% 57% / cover; filter: var(--art); }
  .caption { padding: 10px 14px; }
  .stats { display: flex; justify-content: space-between; margin: 24px 0; }
  strong { display: block; font-size: clamp(16px, 4vw, 22px); font-weight: 550; color: var(--text); }
  .spark { display: flex; gap: 3px; height: 55px; align-items: end; }
  .spark i { flex: 1; max-width: 15px; background: var(--accent); border-radius: 4px 4px 0 0; }
  @media (max-width: 430px) {
    dialog { padding: 16px; }
    nav button { font-size: 12px; }
  }
</style>
