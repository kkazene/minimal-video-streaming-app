import { writable } from 'svelte/store';

// Helper to extract the video ID from the URL hash
const getIdFromHash = () => {
  const hash = window.location.hash;
  return hash.startsWith('#/video/') ? hash.replace('#/video/', '') : null;
};

// Create the writable store, initialized with the current URL hash
export const currentVideoId = writable(getIdFromHash());

// 1. Sync URL Hash -> Store (Handles back/forward browser buttons)
window.addEventListener('hashchange', () => {
  currentVideoId.set(getIdFromHash());
});

// 2. Sync Store -> URL Hash (Handles programmatic store updates)
currentVideoId.subscribe(id => {
  if (id) {
    window.location.hash = `#/video/${id}`;
  } else {
    // Clear the hash if the ID is null (e.g., going back to upload screen)
    window.location.hash = '';
  }
});
