<script lang="ts">
  import { fade } from 'svelte/transition';
  import { islandState } from '../state/island.svelte';

  // Still frame while paused / idle, animated scene while music plays.
  const isPlaying = $derived(islandState.isPlaying);
</script>

<!-- Triss visualizer: the still frame sits underneath, and the animated scene
     fades in over it when the music starts and fades back out when it pauses. -->
<div class="triss-visualizer">
  <img
    class="viz-still"
    src="/triss/music-room-still.png"
    alt=""
    draggable="false"
    decoding="async"
  />

  {#if isPlaying}
    <img
      class="viz-gif"
      src="/triss/music-room.gif"
      alt=""
      draggable="false"
      decoding="async"
      transition:fade={{ duration: 240 }}
    />
  {/if}
</div>

<style>
  .triss-visualizer {
    /* Absolute so it matches the stage box exactly: percentage heights inside
       the companion card's flex stage resolve inconsistently in WebKitGTK. */
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #120a17;
  }

  .viz-still,
  .viz-gif {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
    /* The card is 16:9 like the GIF, so contain shows the whole frame */
    object-fit: contain;
    object-position: 50% 50%;
    pointer-events: none;
    user-select: none;
  }
</style>
