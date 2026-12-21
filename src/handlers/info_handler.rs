use axum::Json;

use crate::models::info::AppInfoResponse;

pub async fn app_info() -> Json<AppInfoResponse> {

    let features = vec![
        String::from("Video Calling"),
        String::from("Audio Calling"),
        String::from("Meeting Rooms"),
        String::from("Real-Time Chat"),
        String::from("Screen Sharing"),
    ];

    Json(AppInfoResponse {

        name: String::from("RustMeet"),

        version: env!("CARGO_PKG_VERSION").to_string(),

        description: String::from(
            "Real-time video conferencing platform",
        ),

        backend: String::from("Rust"),

        framework: String::from("Axum"),

        planned_features: features,

    })

}