<script lang="ts">
  import { onMount } from 'svelte';
  import { islandState } from '../state/island.svelte';

  const isPlaying = $derived(islandState.isPlaying);

  let hostEl = $state<HTMLDivElement | undefined>();
  let raf = 0;
  let last = 0;
  let t = 0;
  let bass = 0.05;

  function frame(now: number) {
    raf = requestAnimationFrame(frame);
    if (!hostEl) return;

    const dt = last ? Math.min(0.06, (now - last) / 1000) : 0.016;
    last = now;
    t += dt;

    const spectrum = islandState.audioSpectrum;
    const low = Math.max(spectrum.bands[0] ?? 0, spectrum.bands[1] ?? 0);
    const hasRealAudio = spectrum.energy > 0.015 || low > 0.015;
    // ~112 BPM pulse used until real PipeWire spectrum data arrives
    const pulse = 0.5 + 0.5 * Math.sin(t * Math.PI * 2 * 1.87);

    const target = isPlaying
      ? Math.min(1, hasRealAudio ? 0.18 + low * 1.05 : 0.22 + pulse * 0.62)
      : 0.04;

    // snappy attack, springy release
    bass += (target - bass) * (target > bass ? 0.45 : 0.1);

    hostEl.style.setProperty('--bass', bass.toFixed(3));
    hostEl.style.setProperty('--bob', `${(-bass * 4.2).toFixed(2)}px`);
    hostEl.style.setProperty('--chest', `${(bass * 3.1).toFixed(2)}px`);
    hostEl.style.setProperty('--chest-scale', `${(1 + bass * 0.055).toFixed(3)}`);
    hostEl.style.setProperty('--sway', `${(Math.sin(t * 1.15) * 1.35).toFixed(2)}deg`);
  }

  onMount(() => {
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  });
</script>

<div class="triss-visualizer" class:paused={!isPlaying} bind:this={hostEl}>
  <div class="viz-glow"></div>
  <div class="viz-ring ring-a"></div>
  <div class="viz-ring ring-b"></div>
  <div class="viz-floor"></div>

  <div class="dancer-sway">
    <div class="dancer-thump">
      <img class="dancer-art" src="/triss/music.webp" alt="" draggable="false" decoding="async" />
      <img
        class="dancer-art dancer-chest"
        src="/triss/music.webp"
        alt=""
        aria-hidden="true"
        draggable="false"
        decoding="async"
      />
    </div>
  </div>

  <div class="viz-beats" aria-hidden="true">
    <span></span><span></span><span></span><span></span><span></span>
  </div>
</div>

<style>
  .triss-visualizer {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    background:
      radial-gradient(circle at 50% 78%, rgba(244, 114, 182, 0.22), transparent 58%),
      radial-gradient(circle at 50% 40%, rgba(56, 189, 248, 0.1), transparent 62%),
      #0b0d12;
  }

  .viz-glow {
    position: absolute;
    left: 50%;
    top: 62%;
    width: 62%;
    aspect-ratio: 1;
    transform: translate(-50%, -50%) scale(calc(0.82 + var(--bass, 0.05) * 0.4));
    background: radial-gradient(
      circle,
      rgba(244, 114, 182, 0.34),
      rgba(192, 132, 252, 0.14) 45%,
      transparent 70%
    );
    filter: blur(14px);
    pointer-events: none;
  }

  .viz-ring {
    position: absolute;
    left: 50%;
    top: 70%;
    width: 46%;
    aspect-ratio: 1;
    border-radius: 50%;
    border: 1.5px solid rgba(244, 114, 182, 0.45);
    transform: translate(-50%, -50%) scale(calc(0.6 + var(--bass, 0.05) * 0.55));
    opacity: calc(0.25 + var(--bass, 0.05) * 0.75);
    pointer-events: none;
  }

  .viz-ring.ring-b {
    width: 66%;
    border-color: rgba(129, 140, 248, 0.3);
    transform: translate(-50%, -50%) scale(calc(0.55 + var(--bass, 0.05) * 0.35));
  }

  .viz-floor {
    position: absolute;
    inset: auto 0 0 0;
    height: 26%;
    background: linear-gradient(180deg, transparent, rgba(9, 10, 15, 0.85));
    pointer-events: none;
  }

  .dancer-sway {
    position: relative;
    height: 94%;
    display: flex;
    align-items: center;
    justify-content: center;
    transform: rotate(var(--sway, 0deg));
    transform-origin: 50% 92%;
    z-index: 2;
  }

  .dancer-thump {
    position: relative;
    height: 100%;
    aspect-ratio: 600 / 390;
    transform: translateY(var(--bob, 0px)) scale(calc(1 + var(--bass, 0.05) * 0.02));
    transform-origin: 50% 90%;
    filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.45));
  }

  .dancer-art {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    user-select: none;
    pointer-events: none;
  }

  /* Same artwork again, feathered to her chest, bumped on the beat */
  .dancer-chest {
    -webkit-mask-image: radial-gradient(
      ellipse 13% 10% at 44% 57%,
      #000 45%,
      rgba(0, 0, 0, 0.55) 72%,
      transparent 100%
    );
    mask-image: radial-gradient(
      ellipse 13% 10% at 44% 57%,
      #000 45%,
      rgba(0, 0, 0, 0.55) 72%,
      transparent 100%
    );
    transform: translateY(var(--chest, 0px)) scaleY(var(--chest-scale, 1));
    transform-origin: 44% 46%;
  }

  .viz-beats {
    position: absolute;
    left: 50%;
    bottom: 7%;
    transform: translateX(-50%);
    display: flex;
    align-items: flex-end;
    gap: 3px;
    height: 22px;
    z-index: 3;
    pointer-events: none;
  }

  .viz-beats span {
    width: 3px;
    border-radius: 2px;
    background: linear-gradient(180deg, #f9a8d4, #f472b6);
    box-shadow: 0 0 6px rgba(244, 114, 182, 0.55);
    opacity: 0.85;
    height: calc(4px + var(--bass, 0.05) * 16px);
  }

  .viz-beats span:nth-child(2) {
    height: calc(6px + var(--bass, 0.05) * 12px);
  }

  .viz-beats span:nth-child(3) {
    height: calc(8px + var(--bass, 0.05) * 20px);
  }

  .viz-beats span:nth-child(4) {
    height: calc(5px + var(--bass, 0.05) * 13px);
  }

  .paused .dancer-sway,
  .paused .dancer-thump {
    opacity: 0.92;
  }

  @media (prefers-reduced-motion: reduce) {
    .dancer-sway,
    .dancer-thump,
    .dancer-chest {
      transform: none !important;
    }
  }
</style>
