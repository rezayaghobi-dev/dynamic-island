<script lang="ts">
  import IslandHeader from './IslandHeader.svelte';
  import MediaCompanion from './MediaCompanion.svelte';
  import AudioEqualizer from './AudioEqualizer.svelte';
  import { islandState } from '../state/island.svelte';
  import { resolveArtworkUrl } from '../mediaArtwork';

  const media = $derived(islandState.currentMedia);
  const showCompanion = $derived(islandState.settings.show_media_companion ?? true);
  const artworkUrl = $derived(resolveArtworkUrl(media?.art_url));

  function formatTime(ms: number | null | undefined): string {
    if (!ms || ms <= 0) return '0:00';
    const totalSeconds = Math.floor(ms / 1000);
    const minutes = Math.floor(totalSeconds / 60);
    const seconds = totalSeconds % 60;
    return `${minutes}:${seconds.toString().padStart(2, '0')}`;
  }

  // --- Seekable progress bar -------------------------------------------------
  // Interaction is only enabled when MPRIS reports CanSeek = true and the
  // track has a known duration (live streams report none).
  const canSeek = $derived(
    !!media?.length_ms && media.length_ms > 0 && media.can_seek === true
  );

  let seekBarEl = $state<HTMLDivElement | null>(null);
  let isDragging = $state(false);
  // Local position while dragging / until the player reports the new position.
  let dragMs = $state<number | null>(null);
  let settleTimer: ReturnType<typeof setTimeout> | null = null;

  // Ignore incoming player position updates while dragging.
  const displayMs = $derived(dragMs ?? media?.position_ms ?? 0);

  const progressPercent = $derived.by(() => {
    const length = media?.length_ms;
    if (!length || length <= 0) return 0;
    return Math.min(100, Math.max(0, (displayMs / length) * 100));
  });

  function clearSettleTimer() {
    if (settleTimer) {
      clearTimeout(settleTimer);
      settleTimer = null;
    }
  }

  // Keep the dragged value visible briefly after release so the bar does not
  // snap back to the stale polled position before the player catches up.
  function scheduleSettle() {
    clearSettleTimer();
    settleTimer = setTimeout(() => {
      settleTimer = null;
      dragMs = null;
    }, 1200);
  }

  $effect(() => {
    const reported = media?.position_ms;
    if (
      !isDragging &&
      dragMs !== null &&
      reported != null &&
      Math.abs(reported - dragMs) < 1500
    ) {
      clearSettleTimer();
      dragMs = null;
    }
  });

  function positionFromPointer(e: PointerEvent): number {
    const length = media?.length_ms ?? 0;
    if (!seekBarEl || length <= 0) return 0;
    const rect = seekBarEl.getBoundingClientRect();
    const ratio = rect.width > 0 ? (e.clientX - rect.left) / rect.width : 0;
    return Math.min(length, Math.max(0, Math.round(ratio * length)));
  }

  function handleSeekPointerDown(e: PointerEvent) {
    if (!canSeek || !seekBarEl) return;
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    islandState.handleUserActivity();
    clearSettleTimer();
    isDragging = true;
    dragMs = positionFromPointer(e);
    // Capture so the drag keeps working when the cursor leaves the bar.
    seekBarEl.setPointerCapture(e.pointerId);
  }

  function handleSeekPointerMove(e: PointerEvent) {
    if (!isDragging) return;
    e.preventDefault();
    dragMs = positionFromPointer(e);
  }

  function handleSeekPointerUp(e: PointerEvent) {
    if (!isDragging) return;
    const target = positionFromPointer(e);
    isDragging = false;
    dragMs = target;

    if (seekBarEl?.hasPointerCapture(e.pointerId)) {
      seekBarEl.releasePointerCapture(e.pointerId);
    }

    // Only one seek command is sent, on release.
    islandState.seekMedia(target);
    scheduleSettle();
  }

  function handleSeekPointerCancel(e: PointerEvent) {
    if (!isDragging) return;
    isDragging = false;
    dragMs = null;
    if (seekBarEl?.hasPointerCapture(e.pointerId)) {
      seekBarEl.releasePointerCapture(e.pointerId);
    }
  }

  function handleSeekKeydown(e: KeyboardEvent) {
    if (!canSeek) return;
    const length = media?.length_ms ?? 0;
    if (length <= 0) return;
    const step = e.shiftKey ? 30000 : 5000;
    const current = dragMs ?? media?.position_ms ?? 0;
    let next: number | null = null;

    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next = current + step;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next = current - step;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = length;
    if (next === null) return;

    e.preventDefault();
    e.stopPropagation();
    const clamped = Math.min(length, Math.max(0, next));
    dragMs = clamped;
    islandState.seekMedia(clamped);
    scheduleSettle();
  }

  function handlePlayPause(e: MouseEvent) {
    e.stopPropagation();
    islandState.togglePlayPause();
  }

  function handleNext(e: MouseEvent) {
    e.stopPropagation();
    islandState.nextTrack();
  }

  function handlePrevious(e: MouseEvent) {
    e.stopPropagation();
    islandState.previousTrack();
  }

  function handleBack(e: MouseEvent) {
    e.stopPropagation();
    islandState.openOverview();
  }
</script>

<div class="media-preview-wrapper">
  <IslandHeader compact title={media?.player_name ? `${media.player_name}` : 'Now Playing'}>
    <button
      type="button"
      class="companion-toggle-btn"
      class:active={showCompanion}
      onclick={() => islandState.updateSettings({ show_media_companion: !showCompanion })}
      title={showCompanion ? 'Hide Visual Companion' : 'Show Visual Companion'}
    >
      {showCompanion ? 'Visualizer: ON' : 'Visualizer: OFF'}
    </button>
  </IslandHeader>

  {#if media}
    <div class="track-row">
      <div class="artwork-container">
        {#if artworkUrl}
          <img
            src={artworkUrl}
            alt="Album Art"
            class="artwork-img"
            onerror={(e) => {
              (e.currentTarget as HTMLElement).style.display = 'none';
            }}
          />
        {/if}
        <div class="artwork-fallback" aria-hidden="true">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M9 18V5l12-2v13"></path>
            <circle cx="6" cy="18" r="3"></circle>
            <circle cx="18" cy="16" r="3"></circle>
          </svg>
        </div>
      </div>

      <div class="track-info">
        <div class="track-title-row">
          <h4 class="track-title" title={media.title}>{media.title}</h4>
          <AudioEqualizer size="sm" isPlaying={islandState.isPlaying} />
        </div>
        <p class="track-artist" title={media.artist}>{media.artist}</p>
        {#if media.album}
          <p class="track-album" title={media.album}>{media.album}</p>
        {/if}
      </div>
    </div>

    <!-- Progress bar (click / drag to seek) -->
    {#if media.length_ms}
      <div class="progress-section">
        <div
          bind:this={seekBarEl}
          class="seek-hit"
          class:seekable={canSeek}
          class:dragging={isDragging}
          role="slider"
          aria-label="Playback position"
          aria-valuemin={0}
          aria-valuemax={Math.round(media.length_ms / 1000)}
          aria-valuenow={Math.round(displayMs / 1000)}
          aria-valuetext="{formatTime(displayMs)} of {formatTime(media.length_ms)}"
          aria-disabled={!canSeek}
          tabindex={canSeek ? 0 : -1}
          title={canSeek ? 'Click or drag to seek' : 'Seeking is not supported by this player'}
          onpointerdown={handleSeekPointerDown}
          onpointermove={handleSeekPointerMove}
          onpointerup={handleSeekPointerUp}
          onpointercancel={handleSeekPointerCancel}
          onkeydown={handleSeekKeydown}
        >
          <div class="progress-bar-bg">
            <div
              class="progress-bar-fill"
              class:instant={isDragging || dragMs !== null}
              style="width: {progressPercent}%;"
            ></div>
          </div>
          {#if canSeek}
            <span
              class="progress-thumb"
              style="left: {progressPercent}%;"
              aria-hidden="true"
            ></span>
          {/if}
        </div>
      </div>
    {/if}

    <!-- Playback controls + timestamps in one compact row -->
    <div class="playback-row">
      <span class="playback-time">{formatTime(displayMs)}</span>

      <div class="controls-row">
      <button
        type="button"
        class="ctrl-btn"
        onclick={handlePrevious}
        aria-label="Previous track"
        title="Previous Track"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
          <polygon points="19 20 9 12 19 4 19 20"></polygon>
          <line x1="5" y1="19" x2="5" y2="5" stroke="currentColor" stroke-width="2" stroke-linecap="round"></line>
        </svg>
      </button>

      <button
        type="button"
        class="ctrl-btn play-btn"
        onclick={handlePlayPause}
        aria-label={islandState.isPlaying ? 'Pause' : 'Play'}
        title={islandState.isPlaying ? 'Pause' : 'Play'}
      >
        {#if islandState.isPlaying}
          <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor">
            <rect x="6" y="4" width="4" height="16" rx="1"></rect>
            <rect x="14" y="4" width="4" height="16" rx="1"></rect>
          </svg>
        {:else}
          <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor">
            <polygon points="5 3 19 12 5 21 5 3"></polygon>
          </svg>
        {/if}
      </button>

      <button
        type="button"
        class="ctrl-btn"
        onclick={handleNext}
        aria-label="Next track"
        title="Next Track"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
          <polygon points="5 4 15 12 5 20 5 4"></polygon>
          <line x1="19" y1="5" x2="19" y2="19" stroke="currentColor" stroke-width="2" stroke-linecap="round"></line>
        </svg>
      </button>
      </div>

      <span class="playback-time right">{formatTime(media.length_ms)}</span>
    </div>
  {:else}
    <!-- No Active Player State -->
    <div class="empty-media">
      <div class="empty-icon" aria-hidden="true">
        <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
          <path d="M9 18V5l12-2v13"></path>
          <circle cx="6" cy="18" r="3"></circle>
          <circle cx="18" cy="16" r="3"></circle>
        </svg>
      </div>
      <p class="empty-title">No Media Active</p>
      <p class="empty-desc">
        Start playback in Spotify, VLC, or a browser to control it from the Island.
      </p>
      {#if !showCompanion}
        <button
          type="button"
          class="btn-back-overview"
          onclick={handleBack}
        >
          Back to Overview
        </button>
      {/if}
    </div>
  {/if}

  {#if showCompanion}
    <MediaCompanion />
  {/if}
</div>

<style>
  .companion-toggle-btn {
    height: 22px;
    padding: 0 8px;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    font-size: 10px;
    font-weight: 600;
    color: var(--island-text-secondary, #9ca3af);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .companion-toggle-btn.active {
    background: rgba(59, 130, 246, 0.2);
    border-color: rgba(59, 130, 246, 0.4);
    color: #93c5fd;
  }

  .companion-toggle-btn:hover {
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.25);
  }
  .media-preview-wrapper {
    width: 100%;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
  }

  .track-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 6px;
  }

  .artwork-container {
    width: 36px;
    height: 36px;
    border-radius: 8px;
    position: relative;
    overflow: hidden;
    flex-shrink: 0;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
    background: linear-gradient(135deg, #1e293b, #0f172a);
  }

  .artwork-img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    position: absolute;
    top: 0;
    left: 0;
    z-index: 2;
  }

  .artwork-fallback {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #64748b;
    z-index: 1;
  }

  .track-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden;
  }

  .track-title-row {
    display: flex;
    align-items: center;
    gap: 8px;
    overflow: hidden;
  }

  .track-title {
    margin: 0;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--island-text-primary, #ffffff);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track-artist {
    margin: 0;
    font-size: 11px;
    color: var(--island-text-secondary, #9ca3af);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track-album {
    margin: 0;
    font-size: 10px;
    color: var(--island-text-muted, #6b7280);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .progress-section {
    display: flex;
    flex-direction: column;
    margin-bottom: 2px;
  }

  /* Compact (14px) hit area even though the visible line stays thin */
  .seek-hit {
    position: relative;
    width: 100%;
    height: 14px;
    display: flex;
    align-items: center;
    touch-action: none;
    outline: none;
    user-select: none;
  }

  .seek-hit.seekable {
    cursor: pointer;
  }

  .progress-bar-bg {
    width: 100%;
    height: 4px;
    background: rgba(255, 255, 255, 0.12);
    border-radius: 2px;
    overflow: hidden;
    transition: height 0.15s ease, background 0.15s ease;
  }

  .seek-hit.seekable:hover .progress-bar-bg,
  .seek-hit.seekable:focus-visible .progress-bar-bg,
  .seek-hit.dragging .progress-bar-bg {
    height: 7px;
    background: rgba(255, 255, 255, 0.2);
  }

  .seek-hit.seekable:focus-visible .progress-bar-bg {
    box-shadow: 0 0 0 2px rgba(59, 130, 246, 0.35);
  }

  .progress-bar-fill {
    height: 100%;
    background: #3b82f6;
    border-radius: 2px;
    transition: width 0.3s ease;
  }

  /* No smoothing while scrubbing so the fill tracks the pointer exactly */
  .progress-bar-fill.instant {
    transition: none;
  }

  .progress-thumb {
    position: absolute;
    top: 50%;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.5);
    opacity: 0;
    transform: translate(-50%, -50%) scale(0.6);
    pointer-events: none;
    transition: opacity 0.15s ease, transform 0.15s ease;
  }

  .seek-hit.seekable:hover .progress-thumb,
  .seek-hit.seekable:focus-visible .progress-thumb,
  .seek-hit.dragging .progress-thumb {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }

  .playback-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 6px;
  }

  .playback-time {
    font-size: 10px;
    color: var(--island-text-muted, #6b7280);
    font-variant-numeric: tabular-nums;
    min-width: 28px;
  }

  .playback-time.right {
    text-align: right;
  }

  .controls-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    flex: 1;
    padding-top: 0;
  }

  .ctrl-btn {
    background: none;
    border: none;
    color: var(--island-text-primary, #ffffff);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    transition: background 0.15s ease, transform 0.1s ease, color 0.15s ease;
  }

  .ctrl-btn:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  .ctrl-btn:active {
    transform: scale(0.92);
  }

  .ctrl-btn.play-btn {
    background: #ffffff;
    color: #000000;
    width: 30px;
    height: 30px;
  }

  .ctrl-btn.play-btn:hover {
    background: #e2e8f0;
    transform: scale(1.05);
  }

  .ctrl-btn.play-btn:active {
    transform: scale(0.95);
  }

  /* Empty state */
  .empty-media {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 10px 0 4px 0;
  }

  .empty-icon {
    color: #64748b;
    margin-bottom: 8px;
  }

  .empty-title {
    margin: 0 0 4px 0;
    font-size: 13px;
    font-weight: 600;
    color: var(--island-text-primary, #ffffff);
  }

  .empty-desc {
    margin: 0 0 12px 0;
    font-size: 11px;
    color: var(--island-text-secondary, #9ca3af);
    max-width: 280px;
    line-height: 1.3;
  }

  .btn-back-overview {
    padding: 6px 14px;
    font-size: 11px;
    font-weight: 500;
    border-radius: 6px;
    border: none;
    background: rgba(255, 255, 255, 0.08);
    color: var(--island-text-primary, #ffffff);
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .btn-back-overview:hover {
    background: rgba(255, 255, 255, 0.16);
  }
</style>
