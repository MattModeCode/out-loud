<script lang="ts">
  import Wave from "@tabler/icons-svelte/icons/waveform";
  import Search from "@tabler/icons-svelte/icons/search";
  import Sliders from "@tabler/icons-svelte/icons/adjustments-horizontal";
  import Check from "@tabler/icons-svelte/icons/check";
  import Play from "@tabler/icons-svelte/icons/player-play-filled";
  import Stop from "@tabler/icons-svelte/icons/player-stop-filled";
  import X from "@tabler/icons-svelte/icons/x";
  import { tick, untrack } from "svelte";
  import Orb from "./Orb.svelte";
  import type { Voice } from "./api";

  let { voices, selected, playing, onselect, onpreview }: {
    voices: Voice[];
    selected: string;
    playing: string | null;
    onselect: (id: string) => void;
    onpreview: (id: string) => void;
  } = $props();

  const filters = ["All", "Studio", "Swift", "Female", "Male", "British"];
  let filter = $state("All");
  let searching = $state(false);
  let query = $state("");
  let searchField = $state<HTMLInputElement>();
  let searchButton = $state<HTMLButtonElement>();
  // Start on the saved voice, then keep rows in place as the user compares voices.
  const first = untrack(() => selected);
  const shown = $derived(voices.filter(v => {
    const engine = v.model === "kokoro" ? "Studio" : "Swift";
    return [engine, v.gender, v.accent, "All"].includes(filter)
      && [v.name, v.blurb, v.accent, v.gender, engine].join(" ").toLowerCase().includes(query.trim().toLowerCase());
  }).sort((a, b) => Number(b.id === first) - Number(a.id === first)));

  async function toggleSearch() {
    searching = !searching;
    query = "";
    await tick();
    (searching ? searchField : searchButton)?.focus();
  }
</script>

<section class="panel" aria-label="Voice library">
  <div class="toolbar">
    {#if searching}
      <div class="search">
        <Search size={18} />
        <input type="search" aria-label="Search voices" placeholder="Search voices" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" bind:this={searchField} bind:value={query}
          onkeydown={e => { if (e.key === "Escape") { e.preventDefault(); toggleSearch(); } }} />
      </div>
      <button class="icon" aria-label="Close search" onclick={toggleSearch}><X size={19} /></button>
    {:else}
      <h2><Wave size={22} />Voices <small>{voices.length}</small></h2>
      <button class="icon" aria-label="Search voices" title="Search voices" bind:this={searchButton} onclick={toggleSearch}><Search size={20} /></button>
    {/if}
    <label class="more" class:active={filters.indexOf(filter) > 2} title="Filter by voice or accent">
      <Sliders size={20} />
      <select aria-label="Filter voices" bind:value={filter}>
        {#each filters as f}<option value={f}>{f === "All" ? "All voices" : f}</option>{/each}
      </select>
    </label>
  </div>
  <div class="filters" role="group" aria-label="Voice engine">
    {#each filters.slice(0, 3) as f}
      <button aria-pressed={filter === f} onclick={() => filter = f}
        title={f === "Swift" ? "Fastest start" : f === "Studio" ? "Most natural" : "All voices"}>{f}</button>
    {/each}
    {#if filters.indexOf(filter) > 2}
      <button class="extra" aria-label="Remove {filter} filter" onclick={() => filter = "All"}>{filter}<X size={13} /></button>
    {/if}
  </div>
    <div class="list">
      {#each shown as v (v.id)}
        <div class="voice" class:selected={v.id === selected}>
          <button class="pick" aria-pressed={v.id === selected}
            title={v.blurb} onclick={() => onselect(v.id)}>
            <Orb id={v.id} />
            <span class="details">
              <span class="name">{v.name}{#if v.id === selected}<Check size={16} stroke={2.8} />{/if}</span>
              <span class="meta">{v.accent} · {v.gender}</span>
            </span>
            <span class="badge">{v.model === "kokoro" ? "Studio" : "Swift"}</span>
          </button>
          <button class="preview" class:playing={playing === v.id}
            aria-label={playing === v.id ? 'Stop preview of ' + v.name : 'Preview ' + v.name}
            onclick={() => onpreview(v.id)}>
            {#if playing === v.id}<Stop size={14} />{:else}<Play size={14} />{/if}
          </button>
        </div>
      {:else}
        <div class="empty" role="status">No matching voices.
          <button onclick={() => { query = ""; filter = "All"; (searchField ?? searchButton)?.focus(); }}>Show all voices</button>
        </div>
      {/each}
    </div>
</section>

<style>
  .panel { padding-bottom: 10px; position: relative; animation: enter .42s var(--ease) .1s backwards; }
  .panel::after {
    content: "";
    pointer-events: none;
    position: absolute;
    inset: auto 10px 8px;
    height: 18px;
    background: linear-gradient(transparent, var(--surface));
  }
  .toolbar { padding-right: calc(var(--pad) - 7px); gap: 2px; }
  small { color: var(--muted); font-size: 12px; font-weight: 500; letter-spacing: 0; background: var(--raised); padding: 1px 7px; border-radius: 7px; }
  .more, .search { display: flex; align-items: center; color: var(--muted); }
  .more { position: relative; width: 35px; height: 35px; justify-content: center; border-radius: 9px; }
  .more:hover, .active { background: var(--raised); color: var(--accent); }
  .more:focus-within { outline: 2px solid var(--accent); }
  select { position: absolute; inset: 0; width: 100%; opacity: 0; }
  .search { min-width: 0; flex: 1; gap: 10px; margin-right: 4px; border-bottom: 1px solid var(--accent); }
  input { width: 100%; min-width: 0; background: none; border: 0; padding: 6px 0; outline: none; color: var(--text); }
  .filters { display: flex; gap: 7px; margin: 0 var(--pad) 13px; flex-wrap: wrap; }
  .filters button {
    min-height: 30px;
    border-radius: 16px;
    padding: 0 15px;
    color: var(--muted);
    font-size: 13px;
    border: 1px solid var(--border);
  }
  .filters button:hover { color: var(--text); background: var(--raised); }
  .filters button[aria-pressed=true], .filters .extra { color: var(--accent); background: var(--wash); border-color: transparent; }
  .list { overflow-y: auto; min-height: 0; padding: 3px calc(var(--pad) - 10px) 16px; animation: enter .22s var(--ease); }
  .voice { display: flex; align-items: center; gap: 14px; padding: 0 12px 0 0; border-radius: 13px; border: 1px solid transparent; transition: background .2s, border-color .2s; }
  .voice + .voice { margin-top: 3px; }
  .voice:hover { background: var(--raised); }
  .voice.selected { background: var(--wash); border-color: color-mix(in srgb, var(--accent) 40%, transparent); }
  .pick { flex: 1; justify-content: start; gap: 12px; text-align: left; padding: 10px 0 10px 10px; }
  .details { display: grid; gap: 1px; }
  .name { display: flex; align-items: center; gap: 6px; font-weight: 570; font-size: 15px; }
  .selected .name { color: var(--accent); }
  .meta, .badge { color: var(--muted); font-weight: 430; font-size: 12px; }
  .badge { margin-left: auto; font-size: 11px; padding: 2px 7px; background: color-mix(in srgb, var(--text) 6%, transparent); border-radius: 6px; }
  .preview { width: 32px; height: 32px; border-radius: 50%; border: 1px solid var(--line); }
  .preview:hover, .preview.playing { background: var(--accent); color: var(--ink); border-color: transparent; }
  .empty { display: grid; gap: 8px; text-align: center; padding: 30px; color: var(--muted); }
  .empty button { color: var(--accent); }
  @media (max-width: 420px), (min-width: 761px) and (max-width: 925px) {
    .filters button { padding: 0 10px; }
    .voice { gap: 8px; padding-right: 8px; }
    .pick { gap: 8px; padding-left: 7px; }
  }
  @media (max-width: 360px) { .badge { display: none; } }
</style>
