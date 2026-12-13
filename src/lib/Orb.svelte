<script lang="ts">
  import { onMount } from "svelte";

  /** level(): 0..1 audio loudness right now; read every frame. */
  let { size = 260, level = () => 0, theme = "aurora", active = false }: {
    size?: number;
    level?: () => number;
    theme?: string;
    active?: boolean;
  } = $props();

  let canvas: HTMLCanvasElement;
  let colors = ["#a78bfa", "#67e8f9", "#86efac"];

  function readColors() {
    const s = getComputedStyle(canvas);
    colors = ["--a1", "--a2", "--a3"].map((v) => s.getPropertyValue(v).trim() || "#fff");
  }

  $effect(() => {
    theme;
    if (canvas) requestAnimationFrame(readColors);
  });

  onMount(() => {
    const ctx = canvas.getContext("2d")!;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = size * dpr;
    canvas.height = size * dpr;
    ctx.scale(dpr, dpr);
    readColors();
    const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
    let smooth = 0;
    let raf = 0;
    let last = 0;

    const draw = (now: number) => {
      raf = requestAnimationFrame(draw);
      // idle breathing does not need 60 fps; halve the work when nothing plays
      if (!active && now - last < 32) return;
      last = now;
      const target = level();
      smooth += (target - smooth) * (target > smooth ? 0.45 : 0.12);
      const t = reduce ? 0 : now / 1000;
      const c = size / 2;
      ctx.clearRect(0, 0, size, size);
      ctx.globalCompositeOperation = "lighter";
      for (let i = 0; i < 3; i++) {
        const w = 0.35 + i * 0.17;
        const ox = Math.cos(t * w + i * 2.1) * size * (0.07 + smooth * 0.05);
        const oy = Math.sin(t * w * 1.3 + i) * size * (0.07 + smooth * 0.05);
        const r = size * (0.27 + 0.025 * Math.sin(t * 1.1 + i) + smooth * 0.12);
        const g = ctx.createRadialGradient(c + ox, c + oy, 0, c + ox, c + oy, r);
        g.addColorStop(0, colors[i] + "e6");
        g.addColorStop(0.55, colors[i] + "55");
        g.addColorStop(1, colors[i] + "00");
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(c + ox, c + oy, r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalCompositeOperation = "source-over";
      // a thin ring that ripples with the voice
      ctx.lineWidth = 1.5;
      for (let k = 0; k < 2; k++) {
        const rr = size * (0.36 + k * 0.07 + smooth * 0.06 * (k + 1));
        ctx.strokeStyle = colors[k + 1] + (k ? "30" : "55");
        ctx.beginPath();
        for (let a = 0; a <= 64; a++) {
          const th = (a / 64) * Math.PI * 2;
          const wob = 1 + Math.sin(th * 5 + t * (2 + k)) * 0.012 * (1 + smooth * 6);
          const x = c + Math.cos(th) * rr * wob;
          const y = c + Math.sin(th) * rr * wob;
          a ? ctx.lineTo(x, y) : ctx.moveTo(x, y);
        }
        ctx.stroke();
      }
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  });
</script>

<canvas bind:this={canvas} style:width="{size}px" style:height="{size}px" aria-hidden="true"></canvas>

<style>
  canvas {
    display: block;
  }
</style>
