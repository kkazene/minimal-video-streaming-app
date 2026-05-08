<script>
  import { onMount, onDestroy } from 'svelte';
  import Hls from 'hls.js';
  import { currentVideoId } from '../stores.js';

  let videoElement;
  let hls;
  let error = null;
  let loading = true;

  // Reactive statement that re-runs whenever the videoId from the store changes
  $: if ($currentVideoId) {
    // Use relative URL to route through Vite proxy
    const videoSrc = `/stream/${$currentVideoId}/playlist.m3u8`;


    if (Hls.isSupported()) {
      hls = new Hls({
        // Tweak settings for faster startup
        maxBufferLength: 30,
        maxMaxBufferLength: 600,
      });
      
      hls.loadSource(videoSrc);
      hls.attachMedia(videoElement);
      
      hls.on(Hls.Events.MANIFEST_PARSED, () => {
        loading = false;
        videoElement.play().catch(e => console.log("Autoplay prevented", e));
      });

      hls.on(Hls.Events.ERROR, (event, data) => {
        if (data.fatal) {
          switch (data.type) {
            case Hls.ErrorTypes.NETWORK_ERROR:
              error = "Network error. The video might still be processing. Retrying...";
              hls.startLoad();
              break;
            case Hls.ErrorTypes.MEDIA_ERROR:
              error = "Media error encountered. Trying to recover...";
              hls.recoverMediaError();
              break;
            default:
              error = "Fatal error playing video.";
              hls.destroy();
              break;
          }
        }
      });
    } else if (videoElement.canPlayType('application/vnd.apple.mpegurl')) {
      // Native HLS support (Safari)
      videoElement.src = videoSrc;
      videoElement.addEventListener('loadedmetadata', () => {
        loading = false;
        videoElement.play();
      });
    } else {
      error = "Your browser does not support HLS playback.";
    }
  }

  onMount(() => {}); // Keep onMount if you need it for other one-time setup

  onDestroy(() => {
    if (hls) {
      hls.destroy();
    }
  });
</script>

<div class="player-container">
  <h2>Playing Video</h2>
  <p class="id-badge">ID: {$currentVideoId}</p>

  {#if error}
    <div class="error-banner">{error}</div>
  {/if}

  <div class="video-wrapper">
    {#if loading && !error}
      <div class="loading-overlay">Buffering stream...</div>
    {/if}
    <!-- svelte-ignore a11y-media-has-caption -->
    <video 
      bind:this={videoElement} 
      controls 
      playsinline
    ></video>
  </div>
</div>

<style>
  .player-container {
    background: #222;
    padding: 2rem;
    border-radius: 8px;
    box-shadow: 0 4px 6px rgba(0,0,0,0.3);
    width: 100%;
    box-sizing: border-box;
  }
  .id-badge {
    font-family: monospace;
    color: #888;
    background: #111;
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
    display: inline-block;
    margin-bottom: 1.5rem;
  }
  .video-wrapper {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: #000;
    border-radius: 4px;
    overflow: hidden;
  }
  video {
    width: 100%;
    height: 100%;
    outline: none;
  }
  .loading-overlay {
    position: absolute;
    top: 0; left: 0; right: 0; bottom: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0,0,0,0.7);
    color: #4ade80;
    z-index: 10;
  }
  .error-banner {
    background: rgba(239, 68, 68, 0.1);
    color: #ef4444;
    border: 1px solid #ef4444;
    padding: 1rem;
    border-radius: 4px;
    margin-bottom: 1rem;
  }
</style>
