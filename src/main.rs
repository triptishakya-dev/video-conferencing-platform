use axum::{
    routing::get,
    Json,
    Router,
};

use serde::Serialize;

use tokio::net::TcpListener;

#[derive(Serialize)]
struct HealthResponse {
    success: bool,
    message: String,
    version: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/health", get(health_check));

    let address = "127.0.0.1:3000";

    let listener = TcpListener::bind(address)
        .await
        .expect("Failed to bind server address");

    println!("================================");

    println!("RustMeet Backend");

    println!("Server running at http://{}", address);

    println!("Health API: http://{}/health", address);

    println!("================================");

    axum::serve(listener, app)
        .await
        .expect("Server failed to start");
}

async fn home() -> &'static str {
    "Welcome to RustMeet Video Conferencing Platform"
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        success: true,
        message: String::from("Server is running successfully"),
        version: String::from("1.0.0"),
    })
}