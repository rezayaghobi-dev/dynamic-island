<script lang="ts">
  import type { MascotState } from '../types';

  interface Props {
    mood?: MascotState;
    /** Minimized pill: crop tight on her head and torso so she stays readable. */
    compact?: boolean;
    /** Rapid clicks on her rear view: red cheeks and a glare. */
    spanked?: boolean;
    /** Extra pose picked with the companion dock's refresh button. */
    pose?: 'recline' | 'sitted' | 'allfours';
  }

  let { mood = 'sleeping', compact = false, spanked = false, pose = 'recline' }: Props = $props();

  const dancing = $derived(mood === 'music');
  const petting = $derived(mood === 'petting');
  const flirty = $derived(mood === 'flirty');
  const sitted = $derived(pose === 'sitted');
  const allFours = $derived(pose === 'allfours');
  const extraPose = $derived(sitted || allFours);
  const alert = $derived(mood === 'alert');
  /** Same body and face, just glasses on and her eyes lowered over her work. */
  const focused = $derived(mood === 'typing' || mood === 'agent');
  /** Eyes stay open; only the click-to-kiss reaction closes them. */
  const eyesShut = $derived(petting);

  const poses = {
    hipOpen: '/triss/hip-open.webp',
    kissOpen: '/triss/kiss-open.webp',
    kissShut: '/triss/kiss-closed.webp',
    music: '/triss/music.webp',
    glasses: '/triss/glasses.webp',
    back: '/triss/back.webp',
    backBlush: '/triss/back-blush.webp',
    backSpanked: '/triss/back-spanked.webp',
    sitted: '/triss/sitted.jpg',
    sittedBlush: '/triss/sitted-blush.jpg',
    allFours: '/triss/on-all-four.jpg',
    backAllFours: '/triss/back-on-all-four.jpg',
  };

  /* Hovering her lower back once the rear view is up for a while makes her enjoy it */
  const BUTT_DELAY = 4000;
  let backImgEl: HTMLImageElement | undefined = $state();
  let enjoying = $state(false);
  let enjoyTimer: ReturnType<typeof setTimeout> | null = null;

  function stopEnjoying() {
    if (enjoyTimer) {
      clearTimeout(enjoyTimer);
      enjoyTimer = null;
    }
    enjoying = false;
  }

  $effect(() => {
    if (!flirty || extraPose || !backImgEl) {
      stopEnjoying();
      return;
    }
    const img = backImgEl;
    const IMG_W = 600;
    const IMG_H = 373;

    /** Butt / upper thigh band of the rear view, in image fractions. */
    function overButt(e: PointerEvent) {
      const r = img.getBoundingClientRect();
      if (!r.width || !r.height) return false;
      // the <img> is letterboxed inside its box by object-fit: contain
      const scale = Math.min(r.width / IMG_W, r.height / IMG_H);
      const w = IMG_W * scale;
      const h = IMG_H * scale;
      const x = (e.clientX - (r.left + (r.width - w) / 2)) / w;
      const y = (e.clientY - (r.top + (r.height - h) / 2)) / h;
      return x >= 0.37 && x <= 0.63 && y >= 0.46 && y <= 0.79;
    }

    function onMove(e: PointerEvent) {
      if (!overButt(e)) {
        stopEnjoying();
        return;
      }
      if (enjoying || enjoyTimer) return;
      enjoyTimer = setTimeout(() => {
        enjoyTimer = null;
        enjoying = true;
      }, BUTT_DELAY);
    }

    window.addEventListener('pointermove', onMove);
    return () => {
      window.removeEventListener('pointermove', onMove);
      stopEnjoying();
    };
  });
</script>

<div
  class="triss-sprite"
  class:compact
  class:dancing
  class:petting
  class:flirty
  class:alert
  class:focused
  class:enjoying
  class:spanked
  class:sitted
  class:allfours={allFours}
  class:eyes-shut={eyesShut}
  aria-hidden="true"
>
  <div class="triss-body">
    <img class="triss-img triss-hip triss-open" src={poses.hipOpen} alt="" draggable="false" decoding="async" />
    <img class="triss-img triss-kiss triss-open" src={poses.kissOpen} alt="" draggable="false" decoding="async" />
    <img class="triss-img triss-kiss triss-shut" src={poses.kissShut} alt="" draggable="false" decoding="async" />
    <img class="triss-img triss-music" src={poses.music} alt="" draggable="false" decoding="async" />

    <!-- Glasses on, eyes lowered over whatever she is working on -->
    <img class="triss-img triss-glasses" src={poses.glasses} alt="" draggable="false" decoding="async" />

    <!-- Extra poses from the companion dock's refresh button -->
    {#if extraPose}
      <div class="triss-pose-layer">
        <img
          class="triss-img triss-pose-base"
          src={sitted ? poses.sitted : poses.allFours}
          alt=""
          draggable="false"
          decoding="async"
        />
        <img
          class="triss-img triss-pose-blush"
          src={sitted ? poses.sittedBlush : poses.backAllFours}
          alt=""
          draggable="false"
          decoding="async"
        />
      </div>
    {/if}

    <!-- Full rear view she rolls into after a long hover -->
    <div class="triss-back-layer">
      <div class="triss-back-frame">
        <img
          class="triss-img triss-back"
          src={poses.back}
          alt=""
          draggable="false"
          decoding="async"
          bind:this={backImgEl}
        />
        <img
          class="triss-img triss-back triss-back-blush"
          src={poses.backBlush}
          alt=""
          draggable="false"
          decoding="async"
        />
        <img
          class="triss-img triss-back triss-back-spanked"
          src={poses.backSpanked}
          alt=""
          draggable="false"
          decoding="async"
        />

        <!-- Saliva beads that well up and drip while she enjoys it -->
        <span class="saliva s1"></span>
        <span class="saliva s2"></span>
        <span class="saliva s3"></span>
      </div>
    </div>

    <!-- Hearts that leave her lips whenever she blows a kiss -->
    <span class="triss-heart triss-heart-idle h1">♥</span>
    <span class="triss-heart triss-heart-idle h2">♥</span>
    <span class="triss-heart triss-heart-idle h3">♥</span>

    <!-- Hearts while being petted -->
    <span class="triss-heart triss-heart-pet p1">♥</span>
    <span class="triss-heart triss-heart-pet p2">♥</span>
    <span class="triss-heart triss-heart-pet p3">♥</span>
    <span class="triss-heart triss-heart-pet p4">♥</span>

    <!-- Love hearts while she shows off her blushing sitted pose -->
    {#if sitted}
      <span class="triss-heart triss-heart-love lv1">♥</span>
      <span class="triss-heart triss-heart-love lv2">♥</span>
      <span class="triss-heart triss-heart-love lv3">♥</span>
      <span class="triss-heart triss-heart-love lv4">💗</span>
    {/if}

    <!-- Little rub sparkles at her lower back / hip -->
    <span class="rub-spark r1">♥</span>
    <span class="rub-spark r2">✦</span>
    <span class="rub-spark r3">♥</span>
  </div>
</div>

<style>
  .triss-sprite {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    filter: drop-shadow(0 0 6px rgba(249, 115, 22, 0.35));
  }

  .triss-body {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    transform-origin: 27% 34%;
    animation: trissBreathe 5s ease-in-out infinite;
    will-change: transform;
  }

  .triss-img {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 100%;
    height: auto;
    max-height: 100%;
    object-fit: contain;
    object-position: center;
    transform: translate(-50%, -50%);
    opacity: 0;
    pointer-events: none;
    user-select: none;
  }

  /* Compact pill: zoom into her head and shoulders so the face stays readable */
  .triss-sprite.compact {
    overflow: hidden;
    border-radius: 8px;
  }

  .triss-sprite.compact .triss-img {
    width: 196%;
    height: auto;
    max-height: none;
    left: -5.5%;
    top: -2px;
    object-fit: contain;
    transform: none;
  }

  /* Only the arm pose and eye state that belong to the current mood are painted */
  .triss-sprite:not(.eyes-shut) .triss-shut {
    display: none;
  }

  .triss-sprite.eyes-shut .triss-open {
    display: none;
  }

  /* Hand-on-hip and kiss-blow alternate through the idle loop */
  .triss-sprite .triss-hip {
    animation: trissHipCycle 10s ease-in-out infinite;
  }

  .triss-sprite .triss-kiss {
    animation: trissKissCycle 10s ease-in-out infinite;
  }

  /* Music, focused and back poses stay hidden unless their mood is active */
  .triss-sprite .triss-music,
  .triss-sprite .triss-glasses {
    opacity: 0;
  }

  /* ================= FOCUSED: TYPING / AGENT ================= */
  /* Same reclining pose, glasses added, her eyes lowered instead of on you */
  .triss-sprite.focused .triss-hip,
  .triss-sprite.focused .triss-kiss,
  .triss-sprite.focused .triss-music {
    animation: none;
    opacity: 0;
  }

  .triss-sprite.focused .triss-glasses {
    opacity: 1;
  }

  /* ================= EXTRA POSES: REFRESH BUTTON ================= */
  .triss-sprite.sitted .triss-hip,
  .triss-sprite.sitted .triss-kiss,
  .triss-sprite.sitted .triss-music,
  .triss-sprite.sitted .triss-glasses,
  .triss-sprite.allfours .triss-hip,
  .triss-sprite.allfours .triss-kiss,
  .triss-sprite.allfours .triss-music,
  .triss-sprite.allfours .triss-glasses {
    display: none;
  }

  .triss-pose-layer {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(180deg, rgb(39, 22, 33), rgb(43, 32, 64));
    animation: trissPoseIn 0.4s ease both;
  }

  /* The artwork carries its own dock-coloured background; overscan a little
     so it fills the whole stage and sits at the reclining pose's size. */
  .triss-pose-layer .triss-img {
    transform: translate(-50%, -50%) scale(1.22);
  }

  .triss-sprite .triss-pose-base {
    opacity: 1;
    transition: opacity 0.35s ease;
  }

  /* The rear view is a different pose, not a recolour: never stack both. */
  .triss-sprite.allfours.flirty .triss-pose-base {
    opacity: 0;
  }

  .triss-sprite .triss-pose-blush {
    opacity: 0;
    transition: opacity 0.5s ease;
  }

  .triss-sprite.flirty .triss-pose-blush {
    opacity: 1;
  }

  @keyframes trissPoseIn {
    0% { opacity: 0; transform: scale(0.96); }
    100% { opacity: 1; transform: scale(1); }
  }

  .triss-back-layer {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    pointer-events: none;
    perspective: 700px;
    transition: opacity 0.25s ease;
    transform-style: preserve-3d;
  }

  .triss-sprite .triss-back {
    opacity: 1;
  }

  @keyframes trissBreathe {
    0%, 100% { transform: translateY(0) scale(1); }
    50% { transform: translateY(-0.35px) scale(1.008); }
  }

  @keyframes trissHipCycle {
    0%, 36% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
    42%, 90% { opacity: 0; transform: translate(-50%, -50%) scale(0.995); }
    96%, 100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
  }

  @keyframes trissKissCycle {
    0%, 36% { opacity: 0; transform: translate(-50%, -50%) scale(0.995); }
    42%, 90% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
    96%, 100% { opacity: 0; transform: translate(-50%, -50%) scale(0.995); }
  }

  /* ================= MUSIC: PINK HEADPHONES ================= */
  .triss-sprite.dancing .triss-hip,
  .triss-sprite.dancing .triss-kiss {
    display: none;
  }

  .triss-sprite.dancing .triss-body {
    animation: trissSway 2.8s ease-in-out infinite;
  }

  .triss-sprite.dancing .triss-music {
    opacity: 1;
    filter: drop-shadow(0 0 7px rgba(244, 114, 182, 0.55));
    animation: trissMusicBob 1.05s ease-in-out infinite;
    will-change: transform;
  }

  @keyframes trissSway {
    0%, 100% { transform: rotate(1.5deg) translateY(0) scale(1); }
    50% { transform: rotate(-1.5deg) translateY(-0.4px) scale(1.006); }
  }

  @keyframes trissMusicBob {
    0%, 100% { transform: translate(-50%, -50%) rotate(-0.6deg) scale(1); }
    50% { transform: translate(-50%, -50%) rotate(0.7deg) translateY(-0.8px) scale(1.012); }
  }

  /* ================= PETTING ================= */
  .triss-sprite.petting .triss-hip {
    animation: none;
    opacity: 0;
  }

  .triss-sprite.petting .triss-kiss {
    animation: trissKissPulse 1.8s ease-in-out infinite;
    opacity: 1;
  }

  .triss-sprite.petting .triss-body {
    animation: trissPetBounce 0.45s ease-in-out 4 alternate;
  }

  @keyframes trissKissPulse {
    0%, 100% { transform: translate(-50%, -50%) scale(1); }
    45% { transform: translate(-50%, -50%) scale(1.02); }
  }

  @keyframes trissPetBounce {
    0% { transform: translateY(0) scale(1); }
    100% { transform: translateY(-1.2px) scale(1.015); }
  }

  /* ================= FLIRTY: ROLLED OVER, BACK RUB ================= */
  .triss-sprite.flirty .triss-hip,
  .triss-sprite.flirty .triss-kiss,
  .triss-sprite.flirty .triss-music {
    display: none;
  }

  .triss-sprite.flirty .triss-body {
    animation: none;
  }

  .triss-sprite.flirty:not(.sitted):not(.allfours) .triss-back-layer {
    opacity: 1;
    animation: trissRollIn 0.85s cubic-bezier(0.2, 0.85, 0.3, 1) both;
  }

  .triss-sprite.flirty:not(.sitted):not(.allfours) .triss-back {
    animation: trissBackRock 2.4s ease-in-out 0.85s infinite;
    will-change: transform;
  }

  @keyframes trissRollIn {
    0% { opacity: 0; transform: rotateY(-100deg) scale(0.92); }
    55% { opacity: 1; }
    100% { opacity: 1; transform: rotateY(0deg) scale(1); }
  }

  /* Bodies rock gently while her hand works her lower back */
  @keyframes trissBackRock {
    0%, 100% { transform: translate(-50%, -50%) rotate(-1.2deg) translateY(0); }
    50% { transform: translate(-50%, -50%) rotate(1.2deg) translateY(-1px); }
  }

  /* ================= ENJOYING: HOVER HER LOWER BACK ================= */
  .triss-back-frame {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  /* The flushed, tongue-out version fades in over the plain rear view */
  .triss-sprite .triss-back-blush {
    opacity: 0;
    transition: opacity 0.6s ease;
  }

  .triss-sprite.enjoying .triss-back-blush {
    opacity: 1;
  }

  /* Spanked: red cheeks + a glare, with a short indignant shake */
  .triss-sprite .triss-back-spanked {
    opacity: 0;
    transition: opacity 0.18s ease;
  }

  .triss-sprite.spanked .triss-back-blush {
    opacity: 0;
  }

  .triss-sprite.spanked .triss-back-spanked {
    opacity: 1;
  }

  .triss-sprite.spanked .triss-back-frame .triss-back {
    animation: trissSpankShake 0.16s steps(2, end) 6;
  }

  @keyframes trissSpankShake {
    0% { transform: translate(-50%, -50%) rotate(-2.2deg) translateY(1px); }
    50% { transform: translate(-50%, -50%) rotate(2.2deg) translateY(-1px); }
    100% { transform: translate(-50%, -50%) rotate(-1.4deg) translateY(0.5px); }
  }

  /* She rocks a little harder once she's into it */
  .triss-sprite.enjoying .triss-back {
    animation: trissBackRockEnjoy 1.6s ease-in-out infinite;
  }

  @keyframes trissBackRockEnjoy {
    0%, 100% { transform: translate(-50%, -50%) rotate(-1.8deg) translateY(0.5px); }
    50% { transform: translate(-50%, -50%) rotate(1.8deg) translateY(-1.6px); }
  }

  /* Saliva beads welling at her lips and dripping down */
  .saliva {
    position: absolute;
    left: 35.1%;
    top: 28.6%;
    width: 2.5px;
    height: 3.6px;
    border-radius: 50% 50% 55% 55% / 45% 45% 60% 60%;
    background: rgba(255, 255, 255, 0.92);
    box-shadow: 0 0 3px rgba(186, 224, 255, 0.8);
    opacity: 0;
    pointer-events: none;
  }

  .saliva.s2 {
    left: 35.9%;
    animation-delay: 1.1s;
  }

  .saliva.s3 {
    left: 34.5%;
    animation-delay: 2.2s;
  }

  .triss-sprite.enjoying .saliva {
    animation: trissDrool 3.3s cubic-bezier(0.45, 0, 0.7, 1) infinite;
  }

  @keyframes trissDrool {
    0% { opacity: 0; top: 28.4%; transform: scale(0.45); }
    10% { opacity: 1; top: 28.7%; transform: scale(1); }
    55% { opacity: 0.95; top: 32.6%; transform: scale(0.95); }
    70% { opacity: 0; top: 33.8%; transform: scale(0.7); }
    100% { opacity: 0; top: 33.8%; transform: scale(0.7); }
  }

  /* ================= ALERT ================= */
  .triss-sprite.alert .triss-body {
    animation: trissAlert 1.8s ease-in-out infinite;
  }

  @keyframes trissAlert {
    0%, 100% { transform: translateY(0) scale(1); }
    50% { transform: translateY(-0.5px) scale(1.012); }
  }

  /* ================= KISS + RUB PARTICLES ================= */
  .triss-heart,
  .rub-spark {
    position: absolute;
    left: 19%;
    top: 34%;
    pointer-events: none;
    line-height: 1;
    opacity: 0;
  }

  .triss-heart {
    color: #fb7185;
    font-size: 13px;
    text-shadow: 0 0 7px rgba(244, 63, 94, 0.85);
  }

  .triss-heart.h2 {
    left: 21.5%;
    top: 31.5%;
    font-size: 11px;
  }

  .triss-heart.h3 {
    left: 16.5%;
    top: 37%;
    font-size: 10px;
  }

  .triss-sprite:not(.petting) .triss-heart-idle {
    animation: trissKissHearts 10s ease-out infinite;
  }

  @keyframes trissKissHearts {
    0%, 43% { opacity: 0; transform: translate(0, 0) scale(0.45); }
    47% { opacity: 1; transform: translate(-2px, -5px) scale(0.95); }
    56% { opacity: 0.95; transform: translate(-7px, -22px) scale(1.12); }
    64%, 100% { opacity: 0; transform: translate(-11px, -34px) scale(0.8); }
  }

  .triss-sprite.dancing .triss-heart-idle,
  .triss-sprite.flirty .triss-heart-idle,
  .triss-sprite.sitted .triss-heart-idle,
  .triss-sprite.allfours .triss-heart-idle {
    display: none;
  }

  .triss-heart-pet {
    --pet-x: -6px;
    animation: trissPetHearts 1.15s ease-out infinite;
  }

  .triss-sprite.petting .triss-heart-pet {
    animation-play-state: running;
  }

  .triss-sprite:not(.petting) .triss-heart-pet {
    animation: none;
  }

  .triss-heart-pet.p2 { --pet-x: 8px; left: 22%; top: 33%; animation-delay: 0.18s; }
  .triss-heart-pet.p3 { --pet-x: -12px; left: 17%; top: 37%; animation-delay: 0.36s; }
  .triss-heart-pet.p4 { --pet-x: 3px; left: 24%; top: 29%; animation-delay: 0.54s; }

  @keyframes trissPetHearts {
    0% { opacity: 0; transform: translate(0, 0) scale(0.4); }
    18% { opacity: 1; transform: translate(calc(var(--pet-x) * 0.4), -8px) scale(0.95); }
    70% { opacity: 0.85; }
    100% { opacity: 0; transform: translate(var(--pet-x), -30px) scale(1.15); }
  }

  .rub-spark {
    color: #fb7185;
    font-size: 11px;
    text-shadow: 0 0 7px rgba(244, 63, 94, 0.9);
  }

  .rub-spark.r1 { left: 43%; top: 47%; }
  .rub-spark.r2 { left: 48%; top: 52%; font-size: 9px; color: #fda4af; }
  .rub-spark.r3 { left: 38%; top: 53%; font-size: 9px; }

  .triss-sprite.flirty:not(.sitted):not(.allfours) .rub-spark {
    animation: trissRub 1.3s ease-in-out infinite;
  }

  .triss-sprite.flirty .rub-spark.r2 { animation-delay: 0.35s; }
  .triss-sprite.flirty .rub-spark.r3 { animation-delay: 0.7s; }

  /* Love hearts bubble up around the blushing sitted pose */
  .triss-heart-love {
    color: #fb7185;
    font-size: 14px;
    animation: none;
  }

  .triss-heart-love.lv1 { left: 38%; top: 44%; }
  .triss-heart-love.lv2 { left: 58%; top: 38%; font-size: 11px; }
  .triss-heart-love.lv3 { left: 48%; top: 55%; font-size: 12px; }
  .triss-heart-love.lv4 { left: 63%; top: 52%; font-size: 13px; }

  .triss-sprite.flirty.sitted .triss-heart-love {
    animation: trissLoveFloat 1.9s ease-out infinite;
  }

  .triss-sprite.flirty.sitted .triss-heart-love.lv2 { animation-delay: 0.45s; }
  .triss-sprite.flirty.sitted .triss-heart-love.lv3 { animation-delay: 0.9s; }
  .triss-sprite.flirty.sitted .triss-heart-love.lv4 { animation-delay: 1.35s; }

  @keyframes trissLoveFloat {
    0% { opacity: 0; transform: translateY(4px) scale(0.4) rotate(-6deg); }
    20% { opacity: 1; }
    75% { opacity: 0.9; }
    100% { opacity: 0; transform: translateY(-24px) scale(1.15) rotate(6deg); }
  }

  @keyframes trissRub {
    0%, 100% { opacity: 0; transform: translate(0, 0) scale(0.6) rotate(0deg); }
    40% { opacity: 1; transform: translate(-3px, -4px) scale(1.1) rotate(-10deg); }
    75% { opacity: 0.5; transform: translate(2px, -7px) scale(0.9) rotate(8deg); }
  }

  .triss-sprite.compact .triss-heart,
  .triss-sprite.compact .rub-spark,
  .triss-sprite.compact .saliva {
    display: none;
  }

  /* ================= COMPACT PILL (face crop uses fade-only cycles) ================= */
  .triss-sprite.compact .triss-hip {
    animation: trissFadeHip 10s ease-in-out infinite;
  }

  .triss-sprite.compact .triss-kiss {
    animation: trissFadeKiss 10s ease-in-out infinite;
  }

  .triss-sprite.compact.petting .triss-hip {
    animation: none;
    opacity: 0;
  }

  .triss-sprite.compact.petting .triss-kiss {
    animation: none;
    opacity: 1;
  }

  .triss-sprite.compact.focused .triss-hip,
  .triss-sprite.compact.focused .triss-kiss {
    animation: none;
    opacity: 0;
  }

  .triss-sprite.compact.focused .triss-glasses {
    opacity: 1;
  }

  .triss-sprite.compact.dancing .triss-music {
    top: -2px;
    left: -5.5%;
    transform-origin: center;
    animation: trissCompactMusicBob 1.5s ease-in-out infinite;
  }

  @keyframes trissCompactMusicBob {
    0%, 100% { transform: rotate(-1deg) scale(1); }
    50% { transform: rotate(1deg) translateY(-1.5px) scale(1.015); }
  }

  @keyframes trissFadeHip {
    0%, 36% { opacity: 1; }
    42%, 90% { opacity: 0; }
    96%, 100% { opacity: 1; }
  }

  @keyframes trissFadeKiss {
    0%, 36% { opacity: 0; }
    42%, 90% { opacity: 1; }
    96%, 100% { opacity: 0; }
  }

  @media (prefers-reduced-motion: reduce) {
    .triss-sprite *,
    .triss-sprite *::before,
    .triss-sprite *::after {
      animation: none !important;
    }

    .triss-sprite .triss-hip {
      opacity: 1;
    }
  }
</style>
