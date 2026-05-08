use axum::{
    extract::DefaultBodyLimit,
    http::Method,
    routing::post,
    Router,
};
use std::net::SocketAddr;
use tokio::fs;
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

mod handlers;

use handlers::{get_status, upload_video};

#[tokio::main]
async fn main() {
    // Ensure uploads directory exists
    fs::create_dir_all("uploads").await.unwrap();

    // Configure CORS to allow the Svelte frontend to connect
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    // Build the application router
    let app = Router::new()
        .route("/upload", post(upload_video))
        .route("/status/:video_id", axum::routing::get(get_status))
        // Serve the generated HLS playlists and segments statically
        .nest_service("/stream", ServeDir::new("uploads"))
        .layer(DefaultBodyLimit::max(1024 * 1024 * 1024)) // 1GB limit
        .layer(cors);

    // Run the server on port 8000
    let addr = SocketAddr::from(([0, 0, 0, 0], 8000));
    println!("Backend listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
