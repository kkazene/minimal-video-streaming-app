use axum::{
    extract::{Multipart, Path},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde::Serialize;
use std::path::PathBuf;
use tokio::{fs, io::{AsyncWriteExt, BufWriter}, process::Command};
use uuid::Uuid;

#[derive(Serialize)]
struct UploadResponse {
    video_id: String,
    message: String,
}

// Handler for video uploads
pub async fn upload_video(mut multipart: Multipart) -> Result<impl IntoResponse, StatusCode> {
    let video_id = Uuid::new_v4().to_string();
    let upload_dir = format!("uploads/{}", video_id);

    // Create a unique directory for this video
    if let Err(_) = fs::create_dir_all(&upload_dir).await {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let mut file_path = PathBuf::new();
    let mut upload_successful = false;

    // Process the multipart stream
    while let Ok(Some(mut field)) = multipart.next_field().await {
        if field.name() != Some("video") {
            continue;
        }

        let file_name = field.file_name().unwrap_or("video.mp4").to_string();
        file_path = PathBuf::from(&upload_dir).join(&file_name);

        let file = fs::File::create(&file_path)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        // Use a BufWriter with a 1MB buffer to drastically reduce disk I/O operations
        // This speeds up the upload process significantly, especially on slower container disks
        let mut writer = BufWriter::with_capacity(1024 * 1024, file);

        // Stream the file to disk in chunks to handle large files (up to 1GB)
        while let Some(chunk) = field.chunk().await.map_err(|_| StatusCode::BAD_REQUEST)? {
            writer.write_all(&chunk)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
        writer.flush().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        upload_successful = true;
    }

    if upload_successful && file_path.exists() {
        // Write initial status
        let status_path = format!("uploads/{}/status.json", video_id);
        let _ = fs::write(&status_path, r#"{"status": "processing"}"#).await;

        let video_id_clone = video_id.clone();
        let input_path = file_path.clone();

        // Spawn FFmpeg as a background task to generate HLS segments on-the-fly
        tokio::spawn(async move {
            let output_playlist = format!("uploads/{}/playlist.m3u8", video_id_clone);
            let output_segments = format!("uploads/{}/segment_%03d.ts", video_id_clone);
            let status_path = format!("uploads/{}/status.json", video_id_clone);

            println!("Starting FFmpeg for video {}", video_id_clone);

            // Fast time-to-stream FFmpeg command:
            // -preset ultrafast: Speeds up encoding significantly
            // -hls_time 4: 4-second segments for quick initial load
            // -hls_list_size 0: Keep all segments in the playlist
            // -hls_playlist_type event: Tells player to keep polling for new segments
            // -hls_flags temp_file: Writes segments to a temp file before renaming, preventing 404s on partial reads
            let mut child = match Command::new("ffmpeg")
                .arg("-i")
                .arg(&input_path)
                .arg("-c:v")
                .arg("libx264")
                .arg("-preset")
                .arg("ultrafast")
                .arg("-profile:v")
                .arg("baseline")
                .arg("-level")
                .arg("3.0")
                .arg("-start_number")
                .arg("0")
                .arg("-hls_time")
                .arg("4")
                .arg("-hls_list_size")
                .arg("0")
                .arg("-hls_playlist_type")
                .arg("event")
                .arg("-hls_flags")
                .arg("temp_file")
                .arg("-threads")
                .arg("0")
                .arg("-f")
                .arg("hls")
                .arg("-hls_segment_filename")
                .arg(&output_segments)
                .arg(&output_playlist)
                .spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("Failed to spawn ffmpeg: {}", e);
                        let _ = fs::write(&status_path, r#"{"status": "failed"}"#).await;
                        return;
                    }
                };

            // Poll until playlist exists and contains at least one segment
            loop {
                if let Ok(content) = fs::read_to_string(&output_playlist).await {
                    if content.contains("#EXTINF") {
                        // Playlist is ready and has at least one segment, client can start streaming!
                        let _ = fs::write(&status_path, r#"{"status": "ready"}"#).await;
                        break;
                    }
                }
                if let Ok(Some(_)) = child.try_wait() {
                    break; // Process exited before playlist was created
                }
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }

            // Wait for ffmpeg to completely finish
            match child.wait().await {
                Ok(s) if s.success() => {
                    println!("FFmpeg finished successfully for {}", video_id_clone);
                    let _ = fs::write(&status_path, r#"{"status": "completed"}"#).await;
                },
                _ => {
                    eprintln!("FFmpeg failed for {}", video_id_clone);
                    let _ = fs::write(&status_path, r#"{"status": "failed"}"#).await;
                }
            }
        });

        let response = UploadResponse {
            video_id,
            message: "Upload successful. Processing started.".to_string(),
        };
        Ok((StatusCode::ACCEPTED, Json(response)))
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

pub async fn get_status(Path(video_id): Path<String>) -> Result<impl IntoResponse, StatusCode> {
    let status_path = format!("uploads/{}/status.json", video_id);
    match fs::read_to_string(&status_path).await {
        Ok(content) => Ok((
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            content,
        )
            .into_response()),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}