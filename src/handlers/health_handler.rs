use axum::Json;

use crate::models::health::HealthResponse;

pub async fn home() -> &'static str {

    "Welcome to RustMeet Video Conferencing Platform"

}

pub async fn health_check() -> Json<HealthResponse> {

    Json(HealthResponse {

        success: true,

        message: String::from(
            "Server is running successfully",
        ),

        version: env!("CARGO_PKG_VERSION").to_string(),

    })

}

use axum::{
    routing::get,
    Router,
};

use crate::handlers::health_handler::{
    home,
    health_check,
};

pub fn health_routes() -> Router {

    Router::new()
        .route("/", get(home))
        .route("/health", get(health_check))

}