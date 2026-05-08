<script>
  import { onMount } from 'svelte';
  import Upload from './lib/components/Upload.svelte';
  import Player from './lib/components/Player.svelte';
  import { currentVideoId } from './lib/stores.js';

  function handleHashChange() {
    const hash = window.location.hash;
    if (hash.startsWith('#/video/')) {
      $currentVideoId = hash.replace('#/video/', '');
    } else {
      $currentVideoId = null;
    }
  }

  onMount(() => {
    window.addEventListener('hashchange', handleHashChange);
    handleHashChange(); // Initial check
    return () => {
      window.removeEventListener('hashchange', handleHashChange);
    }
  });
</script>

<main>
  <h1>Private Video Stream</h1>
  
  {#if $currentVideoId}
    <Player />
    <button on:click={() => window.location.hash = ''}>Upload Another Video</button>
  {:else}
    <Upload />
  {/if}
</main>

<style>
  main {
    max-width: 800px;
    width: 100%;
    text-align: center;
  }
  h1 {
    color: #4ade80;
    margin-bottom: 2rem;
  }
  button {
    margin-top: 1rem;
    background: #333;
    color: white;
    border: none;
    padding: 0.5rem 1rem;
    border-radius: 4px;
    cursor: pointer;
  }
  button:hover {
    background: #444;
  }
</style>
