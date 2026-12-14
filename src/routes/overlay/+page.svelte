<script lang="ts">
  import { onMount } from "svelte";
  import { api, onNotice, onReader, onSettings, percentile, type UiState } from "$lib/api";
  import { Playhead } from "$lib/playhead";

  import Orb from "$lib/Orb.svelte";
  import Play from "@tabler/icons-svelte/icons/player-play-filled";
  import Pause from "@tabler/icons-svelte/icons/player-pause-filled";
  import Stop from "@tabler/icons-svelte/icons/player-stop-filled";
  import Info from "@tabler/icons-svelte/icons/info-circle";
  const playhead = new Playhead();

  let ui = $state<UiState | null>(null);
  let visible = $state(false);
  let paused = $state(false);
  let notice = $state<string | null>(null);
  let words = $state<string[]>([]);
  let current = $state(-1);
  let progress = $state(0);
  let voiceName = $state("");
  let voiceId = $state("");
  let level = $state(0);
  let track = $state<HTMLDivElement>();
  let shift = $state(0);
  let frames: number[] = [];

  onMount(() => {
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const unlisten: Promise<() => void>[] = [];
    (async () => {
      ui = await api.state();
      document.documentElement.dataset.theme = ui.settings.theme;
    })();

    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let raf = 0;
    let lastFrame = 0;
    const loop = (now: number) => {
      raf = 0;
      if (!visible || !playhead.active || playhead.paused) return;
      if (lastFrame && ui?.bench) frames.push(now - lastFrame);
      lastFrame = now;
      level = reduced.matches ? 0 : playhead.level(now);
      current = playhead.wordIndex(now);
      progress = playhead.progress(now);
      raf = requestAnimationFrame(loop);
    };
    const kick = () => {
      if (!raf) {
        lastFrame = 0;
        raf = requestAnimationFrame(loop);
      }
    };

    unlisten.push(
      onReader((e) => {
        playhead.apply(e);
        if (e.kind === "started") {
          notice = null;
          visible = false;
          paused = false;
          words = [];
          frames = [];
          voiceId = e.voiceId;
          progress = 0;
          voiceName = ui?.voices.find((v) => v.id === e.voiceId)?.name ?? "";
        } else if (e.kind === "chunk" && e.generation === playhead.generation && playhead.active) {
          visible = true;
          words = playhead.words;
          current = 0;
          kick();
        } else if (e.kind === "paused" && e.generation === playhead.generation) {
          paused = e.paused;
          if (paused) level = 0;
          else kick();
        } else if (e.kind === "finished" && e.generation === playhead.generation) {
          visible = false;
          if (ui?.bench && frames.length > 30) {
            api.reportFrames("overlay", {
              count: frames.length,
              p50: percentile(frames, 0.5),
              p95: percentile(frames, 0.95),
              p99: percentile(frames, 0.99),
              max: Math.max(...frames),
            });
          }
        }
      }),
      onNotice((m) => {
        notice = m;
        words = [];
        visible = true;
        setTimeout(() => {
          if (notice === m) {
            visible = false;
            notice = null;
          }
        }, 1900);
      }),
      onSettings((s) => {
        document.documentElement.dataset.theme = s.theme;
        if (ui) ui.settings = s;
      }),
    );
    return () => {
      cancelAnimationFrame(raf);
      unlisten.forEach((u) => u.then((f) => f()));
    };
  });

  // keep the spoken word in view: slide the line so it sits near the left third
  $effect(() => {
    words;
    current;
    if (!track) return;
    const el = track.querySelector<HTMLElement>(`[data-i="${current}"]`);
    const box = track.parentElement!.clientWidth;
    if (el) shift = Math.max(0, Math.min(el.offsetLeft - box * 0.3, track.scrollWidth - box));
    else shift = 0;
  });
</script>

<div class="stage">
  <div class="pill" class:show={visible} class:notice={!!notice} role="status" aria-live="polite">
    {#if notice}
      <Info size={25} />
    {:else}
      <div class="avatar" style:--level={level}><Orb id={voiceId} /></div>
    {/if}
    <div class="body">
      {#if notice}
        <p class="msg">{notice}</p>
      {:else}
        <div class="line">
          <div class="track" bind:this={track} style:transform="translateX({-shift}px)">
            {#each words as w, i (i)}
              <span data-i={i} class:past={i < current} class:now={i === current}>{w}</span>
            {/each}
          </div>
        </div>
        <div class="foot">
          <span class="voice">{voiceName}{paused ? " · paused" : ""}</span>
          <span class="bar"><i style:transform="scaleX({progress})"></i></span>
        </div>
      {/if}
    </div>
    {#if !notice}
      <div class="ctl">
        <button aria-label={paused ? "Resume" : "Pause"} onclick={() => api.togglePause()}>
          {#if paused}<Play size={18} />{:else}<Pause size={18} />{/if}
        </button>
        <button aria-label="Stop" onclick={() => api.stop()}><Stop size={17} /></button>
      </div>
    {/if}
  </div>
</div>

<style>
  :global(html), :global(body) { background: transparent !important; overflow: hidden; }
  .stage { height: 100vh; display: flex; align-items: end; justify-content: center; padding: 0 30px 26px; }
  .pill {
    display: flex;
    align-items: center;
    width: 100%;
    height: 88px;
    gap: 18px;
    padding: 0 18px 0 24px;
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: 24px;
    box-shadow: 0 8px 24px -5px #0006;
    opacity: 0;
    transform: translateY(16px) scale(.96);
    transition: opacity .2s, transform .35s var(--ease);
  }
  .show { opacity: 1; transform: none; }
  .notice { max-width: 440px; }
  .avatar { position: relative; display: flex; border-radius: 50%; background: var(--wash); padding: 4px; }
  .avatar::before { content: ""; position: absolute; width: 38px; height: 38px; border-radius: 50%; box-shadow: 0 0 0 calc(5px + var(--level) * 6px) var(--wash); }
  .body { min-width: 0; flex: 1; }
  .line { overflow: hidden; }
  .track {
    display: inline-flex;
    position: relative;
    align-items: center;
    gap: .26em;
    white-space: nowrap;
    font-size: 18px;
    color: var(--muted);
    transition: transform .26s var(--ease);
  }
  .track span.past { color: var(--text); }
  .track span.now { color: var(--accent); background: var(--wash); border-radius: 5px; }
  .foot { display: flex; align-items: center; gap: 12px; margin-top: 7px; }
  .voice { font-size: 12px; color: var(--muted); white-space: nowrap; }
  .bar { flex: 1; height: 3px; border-radius: 3px; background: var(--line); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--accent); transform-origin: left; }
  .ctl { display: flex; gap: 8px; }
  .ctl button { width: 38px; height: 38px; border-radius: 50%; background: var(--raised); }
  .ctl button:first-child { background: var(--accent); color: var(--ink); }
  .ctl button:hover { box-shadow: 0 0 0 3px var(--wash); }
</style>
