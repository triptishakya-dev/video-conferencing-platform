use axum::{
    routing::get,
    Router,
};

use crate::handlers::info_handler::app_info;

pub fn info_routes() -> Router {

    Router::new()
        .route("/info", get(app_info))

}