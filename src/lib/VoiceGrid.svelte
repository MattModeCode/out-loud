<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade, scale } from "svelte/transition";
  import type { Voice } from "./api";

  let { voices, selected, playing, onselect, onpreview }: {
    voices: Voice[];
    selected: string;
    playing: string | null;
    onselect: (id: string) => void;
    onpreview: (id: string) => void;
  } = $props();

  const filters = ["All", "Studio", "Swift", "Female", "Male", "British"] as const;
  let filter = $state<(typeof filters)[number]>("All");

  const shown = $derived(
    voices.filter((v) => {
      switch (filter) {
        case "Studio": return v.model === "kokoro";
        case "Swift": return v.model === "supertonic";
        case "Female": return v.gender === "Female";
        case "Male": return v.gender === "Male";
        case "British": return v.accent === "British";
        default: return true;
      }
    }),
  );
</script>

<div class="filters" role="radiogroup" aria-label="Filter voices">
  {#each filters as f (f)}
    <button role="radio" aria-checked={filter === f} class:on={filter === f} onclick={() => (filter = f)}>{f}</button>
  {/each}
</div>

<div class="grid">
  {#each shown as v (v.id)}
    <div
      class="card"
      class:selected={v.id === selected}
      animate:flip={{ duration: 360 }}
      in:scale={{ start: 0.94, duration: 260 }}
      out:fade={{ duration: 120 }}
    >
      <button class="pick" aria-pressed={v.id === selected} aria-label="Use {v.name}" onclick={() => onselect(v.id)}>
        <span class="top">
          <span class="name">{v.name}</span>
          <span class="badge" class:swift={v.model === "supertonic"}>{v.model === "kokoro" ? "Studio" : "Swift"}</span>
        </span>
        <span class="meta">{v.accent} · {v.gender}</span>
        <span class="blurb">{v.blurb}</span>
      </button>
      <button
        class="play"
        class:playing={playing === v.id}
        aria-label="Preview {v.name}"
        onclick={() => onpreview(v.id)}
      >
        {#if playing === v.id}
          <span class="eq" aria-hidden="true"><i></i><i></i><i></i></span>
        {:else}
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5.5v13l11-6.5z" /></svg>
        {/if}
      </button>
      {#if v.id === selected}
        <span class="check" in:scale={{ duration: 300, start: 0.4 }} aria-hidden="true">
          <svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
        </span>
      {/if}
    </div>
  {/each}
</div>

<style>
  .filters {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-bottom: 14px;
  }
  .filters button {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    padding: 5px 12px;
    border-radius: 999px;
    font-size: 12.5px;
    transition: all 0.25s var(--ease-out);
  }
  .filters button:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .filters button.on {
    background: var(--text);
    color: var(--bg);
    border-color: var(--text);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(178px, 1fr));
    gap: 10px;
  }
  .card {
    position: relative;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
    transition: transform 0.35s var(--ease-spring), border-color 0.3s, background 0.3s, box-shadow 0.4s;
  }
  .card:hover {
    transform: translateY(-2px);
    border-color: var(--border-strong);
    background: var(--surface-2);
  }
  .card.selected {
    border-color: color-mix(in srgb, var(--a2) 70%, transparent);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--a2) 40%, transparent), 0 12px 40px -12px var(--glow);
  }
  .pick {
    all: unset;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
    padding: 14px 14px 14px;
    cursor: pointer;
    border-radius: 16px;
  }
  .pick:focus-visible {
    outline: 2px solid var(--a2);
  }
  .top {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    font-family: var(--font-display);
    font-size: 24px;
    line-height: 1;
    letter-spacing: 0.01em;
  }
  .badge {
    font-size: 10px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    padding: 2px 7px;
    border-radius: 999px;
    color: var(--a1);
    border: 1px solid color-mix(in srgb, var(--a1) 45%, transparent);
  }
  .badge.swift {
    color: var(--a3);
    border-color: color-mix(in srgb, var(--a3) 45%, transparent);
  }
  .meta {
    font-size: 12px;
    color: var(--muted);
  }
  .blurb {
    font-size: 12.5px;
    color: var(--faint);
    line-height: 1.35;
    padding-right: 36px;
  }
  .play {
    position: absolute;
    right: 10px;
    bottom: 10px;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: 1px solid var(--border-strong);
    background: var(--surface-2);
    display: grid;
    place-items: center;
    transition: transform 0.3s var(--ease-spring), background 0.2s;
  }
  .play:hover {
    transform: scale(1.1);
    background: var(--a2);
    color: var(--on-accent);
  }
  .play svg {
    width: 14px;
    height: 14px;
    fill: currentColor;
  }
  .play.playing {
    background: var(--a2);
    color: var(--on-accent);
  }
  .eq {
    display: flex;
    gap: 2px;
    align-items: flex-end;
    height: 12px;
  }
  .eq i {
    width: 3px;
    background: currentColor;
    border-radius: 2px;
    animation: eq 0.7s ease-in-out infinite alternate;
  }
  .eq i:nth-child(2) {
    animation-delay: -0.25s;
  }
  .eq i:nth-child(3) {
    animation-delay: -0.5s;
  }
  @keyframes eq {
    from { height: 3px; }
    to { height: 12px; }
  }
  .check {
    position: absolute;
    top: -7px;
    right: -7px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--a2);
    display: grid;
    place-items: center;
    box-shadow: 0 4px 14px -2px var(--glow);
  }
  .check svg {
    width: 13px;
    height: 13px;
    fill: none;
    stroke: var(--on-accent);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
