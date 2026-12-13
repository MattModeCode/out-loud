<script lang="ts">
  let { id }: { id: string } = $props();
  // A stable colour signature lets the player echo the selected voice.
  const palettes = [
    ["#ffefbc","#f39363","#963667"],
    ["#c1fdff","#53b7fc","#3535ab"],
    ["#f2cdff","#bc7cf7","#5337b2"],
    ["#fffdd0","#f4b542","#a14325"],
    ["#fed9ec","#ff91a5","#912580"],
    ["#ccfbff","#51d6d9","#185ba5"],
    ["#e1fbc1","#a7d06b","#125c50"],
    ["#ddffeb","#6fe4c0","#116567"],
  ];
  const seed = $derived([...id].reduce((sum, char) => sum + char.charCodeAt(0), 0));
  const palette = $derived(palettes[seed % palettes.length]);
</script>

<span aria-hidden="true" style:--light={palette[0]} style:--mid={palette[1]} style:--deep={palette[2]} style:--tilt="{seed % 80 - 40}deg"></span>

<style>
  span {
    position: relative;
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    overflow: hidden;
    background: radial-gradient(ellipse at 35% 16%, var(--light), var(--mid) 47%, var(--deep) 90%);
    box-shadow: inset 0 0 1px #fff8;
    transform: rotate(var(--tilt));
  }
  span::before, span::after {
    content: "";
    position: absolute;
    width: 140%;
    height: 102%;
    border-radius: 44%;
    left: -18%;
    top: 46%;
    background: linear-gradient(160deg, var(--light), transparent 48%);
    transform: rotate(-19deg);
  }
  span::after {
    left: -5%;
    top: -58%;
    background: linear-gradient(355deg, var(--mid), transparent 39%);
    box-shadow: 0 3px 6px color-mix(in srgb, var(--deep) 45%, transparent);
    transform: rotate(28deg);
  }
</style>
