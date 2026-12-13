<script lang="ts">
  import { keycaps, type UiState } from "./api";

  let { hotkey, platform, onchange }: {
    hotkey: string;
    platform: UiState["platform"];
    onchange: (hotkey: string) => Promise<string | null>;
  } = $props();

  let recording = $state(false);
  let error = $state<string | null>(null);
  let preview = $state<string[]>([]);

  const MODIFIER_CODES = ["Shift", "Control", "Alt", "Meta", "OS"];

  function onkey(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey) {
      recording = false;
      return;
    }
    const mac = platform === "macos";
    const mods: string[] = [];
    if (mac ? e.metaKey : e.ctrlKey) mods.push("CommandOrControl");
    if (mac && e.ctrlKey) mods.push("Control");
    if (!mac && e.metaKey) mods.push("Super");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    preview = keycaps(mods.join("+"), platform).filter(Boolean);
    if (MODIFIER_CODES.some((m) => e.key === m || e.code.startsWith(m))) return;
    const isFn = /^F\d{1,2}$/.test(e.code);
    if (!mods.length && !isFn) {
      error = "Add a modifier such as ⌘, Ctrl, Alt or Shift.";
      return;
    }
    const combo = [...mods, e.code].join("+");
    recording = false;
    preview = [];
    onchange(combo).then((err) => (error = err));
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="row">
  <div class="caps" aria-live="polite">
    {#each recording ? (preview.length ? preview : ["…"]) : keycaps(hotkey, platform) as k, i (i)}
      <kbd class:ghost={recording}>{k}</kbd>
    {/each}
  </div>
  <button class="btn" class:rec={recording} onclick={() => { error = null; recording = !recording; }}>
    {recording ? "Press keys… (Esc cancels)" : "Change"}
  </button>
</div>
{#if error}<p class="err" role="alert">{error}</p>{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .caps {
    display: flex;
    gap: 6px;
  }
  kbd {
    font-family: var(--font-mono);
    font-size: 13px;
    min-width: 34px;
    text-align: center;
    padding: 7px 10px;
    border-radius: 9px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-bottom-width: 3px;
  }
  kbd.ghost {
    opacity: 0.7;
    border-style: dashed;
  }
  .btn {
    border: 1px solid var(--border-strong);
    background: transparent;
    padding: 7px 14px;
    border-radius: 999px;
    font-size: 12.5px;
  }
  .btn.rec {
    border-color: var(--a1);
    color: var(--a1);
    animation: pulse 1.2s ease-in-out infinite;
  }
  @keyframes pulse {
    50% { box-shadow: 0 0 0 6px color-mix(in srgb, var(--a1) 18%, transparent); }
  }
  .err {
    color: var(--a1);
    font-size: 12.5px;
    margin: 8px 0 0;
  }
</style>
