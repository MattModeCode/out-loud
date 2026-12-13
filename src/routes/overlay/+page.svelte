<script lang="ts">
  import { onMount } from "svelte";
  import { api, onNotice, onReader, onSettings, percentile, type UiState } from "$lib/api";
  import { Playhead } from "$lib/playhead";

  const BARS = 22;
  const playhead = new Playhead();

  let ui = $state<UiState | null>(null);
  let visible = $state(false);
  let paused = $state(false);
  let notice = $state<string | null>(null);
  let words = $state<string[]>([]);
  let current = $state(-1);
  let progress = $state(0);
  let voiceName = $state("");
  let canvas: HTMLCanvasElement;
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

    const ctx = canvas.getContext("2d")!;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const W = 64, H = 64;
    canvas.width = W * dpr;
    canvas.height = H * dpr;
    ctx.scale(dpr, dpr);
    const heights = new Array(BARS).fill(0);
    let raf = 0;
    let lastFrame = 0;
    let colors = ["#a78bfa", "#67e8f9"];

    const loop = (now: number) => {
      if (lastFrame && playhead.active) frames.push(now - lastFrame);
      lastFrame = now;
      const lvl = playhead.level(now);
      // radial bars: each bar follows the level with its own phase, so speech looks alive
      ctx.clearRect(0, 0, W, H);
      const grad = ctx.createLinearGradient(0, 0, W, H);
      grad.addColorStop(0, colors[0]);
      grad.addColorStop(1, colors[1]);
      ctx.strokeStyle = grad;
      ctx.lineCap = "round";
      ctx.lineWidth = 2.6;
      for (let i = 0; i < BARS; i++) {
        const a = (i / BARS) * Math.PI * 2 - Math.PI / 2;
        const wob = 0.55 + 0.45 * Math.sin(now / 140 + i * 1.7);
        const target = lvl * wob;
        heights[i] += (target - heights[i]) * (target > heights[i] ? 0.5 : 0.15);
        const r0 = 15;
        const r1 = r0 + 3 + heights[i] * 13;
        ctx.beginPath();
        ctx.moveTo(32 + Math.cos(a) * r0, 32 + Math.sin(a) * r0);
        ctx.lineTo(32 + Math.cos(a) * r1, 32 + Math.sin(a) * r1);
        ctx.stroke();
      }
      ctx.fillStyle = grad;
      ctx.globalAlpha = 0.9;
      ctx.beginPath();
      ctx.arc(32, 32, 9 + lvl * 2.5, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;

      const wi = playhead.wordIndex(now);
      if (wi !== current) current = wi;
      progress = playhead.progress(now);
      raf = playhead.active || heights.some((h) => h > 0.01) ? requestAnimationFrame(loop) : 0;
    };
    const kick = () => {
      const s = getComputedStyle(document.documentElement);
      colors = [s.getPropertyValue("--a1").trim(), s.getPropertyValue("--a2").trim()];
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
          visible = true;
          paused = false;
          words = [];
          frames = [];
          voiceName = ui?.voices.find((v) => v.id === e.voiceId)?.name ?? "";
          kick();
        } else if (e.kind === "chunk" && e.generation === playhead.generation) {
          words = playhead.words;
          current = 0;
          kick();
        } else if (e.kind === "paused") {
          paused = e.paused;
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
    <canvas bind:this={canvas} class="viz" aria-hidden="true"></canvas>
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
          {#if paused}
            <svg viewBox="0 0 24 24"><path d="M8 5.5v13l11-6.5z" /></svg>
          {:else}
            <svg viewBox="0 0 24 24"><rect x="6.5" y="5" width="4" height="14" rx="1.2" /><rect x="13.5" y="5" width="4" height="14" rx="1.2" /></svg>
          {/if}
        </button>
        <button aria-label="Stop" onclick={() => api.stop()}>
          <svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2.5" /></svg>
        </button>
      </div>
    {/if}
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
    overflow: hidden;
  }
  .stage {
    height: 100vh;
    display: grid;
    place-items: end center;
    padding: 0 30px 26px;
  }
  .pill {
    width: 100%;
    max-width: 560px;
    height: 88px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 12px 0 14px;
    border-radius: 30px;
    background: var(--surface-strong);
    border: 1px solid var(--border-strong);
    box-shadow: 0 18px 50px -16px rgba(0, 0, 0, 0.6), 0 0 0 1px rgba(255, 255, 255, 0.03) inset, 0 0 60px -30px var(--glow);
    backdrop-filter: blur(28px) saturate(1.5);
    -webkit-backdrop-filter: blur(28px) saturate(1.5);
    color: var(--text);
    opacity: 0;
    transform: translateY(26px) scale(0.92);
    filter: blur(6px);
    transition: opacity 0.38s var(--ease-out), transform 0.5s var(--ease-spring), filter 0.4s var(--ease-out), max-width 0.4s var(--ease-out);
  }
  .pill.show {
    opacity: 1;
    transform: none;
    filter: none;
  }
  .pill.notice {
    max-width: 440px;
  }
  .viz {
    width: 64px;
    height: 64px;
    flex: none;
  }
  .body {
    flex: 1;
    min-width: 0;
  }
  .line {
    overflow: hidden;
    mask-image: linear-gradient(90deg, transparent, #000 6%, #000 88%, transparent);
    -webkit-mask-image: linear-gradient(90deg, transparent, #000 6%, #000 88%, transparent);
  }
  .track {
    display: inline-flex;
    gap: 0.32em;
    white-space: nowrap;
    font-family: var(--font-display);
    font-size: 25px;
    line-height: 1.25;
    transition: transform 0.45s var(--ease-out);
    will-change: transform;
  }
  .track span {
    color: var(--faint);
    transition: color 0.25s, text-shadow 0.25s;
  }
  .track span.past {
    color: var(--muted);
  }
  .track span.now {
    color: var(--text);
    text-shadow: 0 0 18px var(--glow);
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 6px;
  }
  .voice {
    font-size: 11px;
    color: var(--muted);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .bar {
    flex: 1;
    height: 3px;
    border-radius: 3px;
    background: var(--surface-2);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: linear-gradient(90deg, var(--a1), var(--a2));
    transform-origin: left;
    transition: transform 0.2s linear;
  }
  .msg {
    margin: 0;
    font-size: 14px;
    color: var(--text);
  }
  .ctl {
    display: flex;
    gap: 6px;
  }
  .ctl button {
    width: 38px;
    height: 38px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: var(--surface-2);
    display: grid;
    place-items: center;
    transition: transform 0.25s var(--ease-spring), background 0.2s;
  }
  .ctl button:hover {
    transform: scale(1.08);
    background: var(--text);
    color: var(--bg);
  }
  .ctl svg {
    width: 15px;
    height: 15px;
    fill: currentColor;
  }
</style>
