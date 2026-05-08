# Architecture & System Design: Minimal Private Video Streaming Service

## 1. Overall Design

The system is designed as a decoupled client-server architecture, prioritizing fast "time-to-stream" using HTTP Live Streaming (HLS). 

```mermaid
graph TD
    Client[Svelte Frontend] -->|1. Upload Video| API(Rust Backend - Axum)
    API -->|2. Save Original| Storage[(Local Filesystem)]
    API -->|3. Spawn Transcoder| FFmpeg[FFmpeg Process]
    FFmpeg -->|4. Write .m3u8 & .ts| Storage
    Client -->|5. Request Playlist| API
    API -->|6. Serve Segments| Client
```

### Components:
*   **Frontend (Svelte):** A lightweight, reactive SPA handling the upload UI (with progress tracking) and the video player (using `hls.js`).
*   **Backend (Rust):** An API server built with `axum` that handles multipart file uploads, serves static HLS segments, and orchestrates video processing. It enforces a strict 1GB upload limit by checking the request body size and rejecting oversized files to prevent resource exhaustion.
*   **API Response Contract:** Upon a successful upload, the API immediately returns a JSON object containing the generated UUID (`video_id`) and a success message, which the frontend uses to track status and construct the shareable stream URL.
*   **Video Processing (FFmpeg):** An external process spawned by the Rust backend to convert uploaded videos into HLS segments (`.ts` files) and a playlist (`.m3u8`).
*   **Storage (Local Filesystem):** For this prototype, videos and their generated segments are stored directly on the server's disk.

## 2. Key Decisions & Justifications

### Why Rust and Axum?
*   **Rust:** Provides memory safety, predictable performance (no garbage collection pauses), and high concurrency, which is ideal for handling large file uploads and streaming I/O.
*   **Axum:** Chosen over Actix or Rocket because it is built directly on top of `tokio` and `hyper`, integrating seamlessly with the modern Rust async ecosystem. It offers excellent ergonomics, routing, and middleware support (like CORS and static file serving) with minimal boilerplate.

### Proxy Routing & Environment Constraints
To handle communication between the frontend and backend, the system utilizes Vite's built-in proxy routing. The frontend development server runs on port 3000, while the Rust backend runs on port 8000. 
*   **Rationale:** The deployment environment enforces a strict constraint where only port 3000 is externally accessible. By configuring the frontend server to proxy specific API routes (e.g., `/upload`, `/stream`, `/status`) to the backend, the entire application can be served through a single exposed port. This approach also eliminates Cross-Origin Resource Sharing (CORS) complexities, as the browser perceives all requests as originating from the same domain.

### Achieving Fast "Time-to-Stream" & Performance Optimizations
To avoid users waiting for a 1GB file to fully transcode, the system uses **On-the-Fly HLS Segmentation** with several key optimizations:
1.  **Efficient Uploads:** The backend uses a 1MB `BufWriter` to batch incoming multipart chunks into memory before writing to disk, drastically reducing disk I/O overhead and speeding up the initial upload.
2.  **Aggressive FFmpeg Tuning:** When a video is uploaded, the backend immediately spawns an asynchronous `ffmpeg` process configured for maximum speed:
    *   `-preset ultrafast` prioritizes encoding speed over compression efficiency.
    *   `-threads 0` ensures FFmpeg utilizes all available CPU cores.
    *   `-hls_time 4` creates small 4-second segments for a quick initial load.
    *   `-hls_playlist_type event` tells the player to keep polling for new segments as they are generated.
    *   `-hls_flags temp_file` writes segments to a temporary file before renaming them, preventing the player from encountering 404 errors on partial reads.
3.  **Smart HTTP Caching:** The Axum backend implements a custom caching middleware for the `/stream` route. It serves the `.m3u8` playlist with `no-cache` (so the player always gets the latest live updates) while caching the immutable `.ts` video segments forever (`max-age=31536000, immutable`), saving bandwidth and eliminating buffering.
4.  **Instant Playback:** Because the playlist and the first few segments are generated within seconds, the frontend can begin streaming the video *while the rest of the file is still being processed in the background*.

### Error Handling & Status Tracking
To provide a robust user experience and handle asynchronous processing gracefully, the system implements a dedicated status tracking mechanism. The frontend polls a simple status endpoint (e.g., `GET /status/{uuid}`) to check the current state of the transcoding job. The status transitions from `processing` to `ready` (when enough segments are available to begin streaming) and finally to `completed` (or `failed` if an error occurs). This ensures users receive immediate, accurate feedback and prevents streaming errors.

### File Storage
For this minimal prototype, the **Local Filesystem** is used. 
*   Uploads are saved to an `uploads/{uuid}/` directory.
*   FFmpeg reads the source file from this directory and writes the `.m3u8` and `.ts` files to the same location.
*   Axum's `ServeDir` middleware exposes this directory to the frontend.
*   **Original File Cleanup (Future Improvement):** After the HLS segments are successfully generated and the job is marked as completed, the original, larger video file can be automatically deleted to conserve disk space.

## 3. Bonus Considerations

### Scalability (Horizontal Scaling)
To scale this architecture to handle thousands of users:
1.  **Decouple Storage:** Move from local storage to an Object Store (Amazon S3, Google Cloud Storage).
2.  **Decouple Processing:** Introduce a message broker (e.g., RabbitMQ, Redis Pub/Sub). The API server accepts the upload, pushes it to S3, and publishes a "transcode job" event.
3.  **Worker Nodes:** A fleet of dedicated Rust worker nodes consumes these events, downloads the original file, runs FFmpeg, and uploads the HLS segments back to S3.
4.  **CDN:** Place a Content Delivery Network (Cloudflare, CloudFront) in front of the storage bucket. HLS segments are static and highly cacheable, meaning the backend rarely serves video traffic directly.

### Cost-Efficiency
*   **Compute:** Rust's low resource footprint means the API server can run on very cheap, low-memory instances. Video processing workers can be run on preemptible/spot instances since jobs can be retried if interrupted.
*   **Bandwidth:** Serving video through a CDN drastically reduces egress costs compared to serving directly from a cloud VM.
*   **Storage:** Implement lifecycle policies on the object store to delete original raw video files after successful HLS segmentation, keeping only the optimized streaming files.

### Performance (Consistent Playback)
*   **Adaptive Bitrate Streaming (ABR):** While the prototype might generate a single bitrate for simplicity, the architecture natively supports ABR. FFmpeg can be configured to output multiple resolutions (e.g., 1080p, 720p, 480p) into a master playlist. The Svelte player (`hls.hlsjs`) will automatically monitor the user's network conditions and seamlessly switch between qualities, ensuring smooth playback regardless of the original file size or the user's internet speed.
