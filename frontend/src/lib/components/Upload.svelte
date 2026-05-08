<script>
  let files;
  let uploading = false;
  let progress = 0;
  let shareableLink = null;
  let error = null;
  let statusInterval = null;

  const MAX_FILE_SIZE = 1024 * 1024 * 1024; // 1GB

  function checkStatus(videoId) {
    fetch(`/status/${videoId}`)
      .then(res => res.json())
      .then(data => {
        if (data.status === 'completed' || data.status === 'ready') {
          clearInterval(statusInterval);
          uploading = false;
          shareableLink = `${window.location.origin}/#/video/${videoId}`;
        } else if (data.status === 'failed') {
          clearInterval(statusInterval);
          uploading = false;
          error = "Video processing failed. Please try a different video.";
        }
      })
      .catch(err => {
        console.error("Error checking status:", err);
      });
  }

  function handleUpload() {
    const file = files[0];
    if (!file) return;

    if (file.size > MAX_FILE_SIZE) {
      error = "File exceeds 1GB limit.";
      return;
    }

    error = null;
    uploading = true;
    progress = 0;
    shareableLink = null;

    const formData = new FormData();
    formData.append('video', file);

    const xhr = new XMLHttpRequest();
    
    xhr.upload.addEventListener('progress', (event) => {
      if (event.lengthComputable) {
        progress = Math.round((event.loaded / event.total) * 100);
      }
    });

    xhr.addEventListener('load', () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        const response = JSON.parse(xhr.responseText);
        const videoId = response.video_id;
        // Start polling for status
        statusInterval = setInterval(() => checkStatus(videoId), 2000);
      } else {
        uploading = false;
        error = "Upload failed. Server responded with status: " + xhr.status;
      }
    });

    xhr.addEventListener('error', () => {
      uploading = false;
      error = "Network error occurred during upload.";
    });

    // Use relative URL to route through Vite proxy
    xhr.open('POST', '/upload');
    xhr.send(formData);
  }
</script>

<div class="upload-container">
  <h2>Upload a Video</h2>
  <p class="subtitle">Max size: 1GB. Supports MP4, WebM, MOV.</p>
  
  <input 
    type="file" 
    accept="video/mp4,video/webm,video/quicktime" 
    bind:files
    disabled={uploading}
  />
  
  <button on:click={handleUpload} disabled={uploading || !files || files.length === 0}>
    {uploading ? 'Uploading...' : 'Upload'}
  </button>

  {#if uploading}
    <div class="progress-bar">
      <div class="progress-fill" style="width: {progress}%"></div>
    </div>
    <p>{progress}%</p>
  {/if}

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if shareableLink}
    <div class="success">
      <p>Upload successful! Share this link:</p>
      <a href={shareableLink}>{shareableLink}</a>
    </div>
  {/if}
</div>

<style>
  .upload-container {
    background: #222;
    padding: 2rem;
    border-radius: 8px;
    box-shadow: 0 4px 6px rgba(0,0,0,0.3);
  }
  .subtitle {
    color: #888;
    font-size: 0.9rem;
    margin-bottom: 1.5rem;
  }
  input[type="file"] {
    display: block;
    margin: 0 auto 1rem auto;
    color: #ccc;
  }
  button {
    background: #4ade80;
    color: #111;
    font-weight: bold;
    border: none;
    padding: 0.75rem 1.5rem;
    border-radius: 4px;
    cursor: pointer;
    font-size: 1rem;
    transition: background 0.2s;
  }
  button:hover:not(:disabled) {
    background: #22c55e;
  }
  button:disabled {
    background: #555;
    cursor: not-allowed;
  }
  .progress-bar {
    width: 100%;
    height: 8px;
    background: #333;
    border-radius: 4px;
    margin-top: 1.5rem;
    overflow: hidden;
  }
  .progress-fill {
    height: 100%;
    background: #4ade80;
    transition: width 0.2s;
  }
  .error {
    color: #ef4444;
    margin-top: 1rem;
  }
  .success {
    margin-top: 1.5rem;
    padding: 1rem;
    background: rgba(74, 222, 128, 0.1);
    border: 1px solid #4ade80;
    border-radius: 4px;
  }
  .success a {
    color: #4ade80;
    word-break: break-all;
  }
</style>
