pub mod health;
pub mod info;

use axum::Router;

use self::health::health_routes;
use self::info::info_routes;

pub fn create_routes() -> Router {

    Router::new()
        .merge(health_routes())
        .nest("/api", info_routes())

}