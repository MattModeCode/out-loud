<script lang="ts">
  import type { Playhead } from "./playhead";

  let { playhead, active, paused }: { playhead: Playhead; active: boolean; paused: boolean } = $props();
  let wave: HTMLDivElement;
  const bars = Array.from({ length: 109 }, (_, i) => {
    const shape = Math.sin(i * .14) ** 2 * .45 + Math.sin(i * .053) ** 4 * .55;
    return Math.round(8 + 90 * shape * (.35 + .65 * Math.sin(i * 12.21) ** 2));
  });

  $effect(() => {
    if (!active || paused) return;
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let raf: number;
    let previous = -1;
    function draw() {
      const current = Math.floor(playhead.progress() * bars.length);
      if (previous !== current) {
        wave.style.setProperty("--progress", (current / bars.length * 100) + "%");
        previous = current;
      }
      if (!reduced.matches) wave.style.transform = "scaleY(" + (.65 + playhead.level() * .7) + ")";
      raf = requestAnimationFrame(draw);
    }
    draw();
    return () => {
      cancelAnimationFrame(raf);
      wave.style.transform = "";
    };
  });
</script>

<div bind:this={wave} class:active aria-hidden="true">
  {#each bars as height, index}
    <i style:--index={index} style:height="{height}%" style:animation-delay="{index * 4}ms"></i>
  {/each}
</div>

<style>
  div {
    display: flex;
    justify-content: space-between;
    align-items: center;
    height: 46px;
    transition: transform .1s;
    opacity: .74;
  }
  div.active { opacity: 1; }
  .active i { background: color-mix(in srgb, var(--accent) clamp(0%, (var(--progress, 0%) - var(--index) * .9174%) * 110, 100%), var(--line)); }
  i { width: .52%; min-height: 3px; border-radius: 4px; background: color-mix(in srgb, var(--accent) calc(90% - var(--index) * .5%), var(--surface)); animation: rise .55s var(--ease) backwards; }
  @keyframes rise { from { transform: scaleY(.08); } }
</style>
