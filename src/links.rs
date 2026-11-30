use axum::{Router, routing::get, routing::post};

use crate::state::AppState;

mod handlers;
pub mod models;
mod service;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/links", post(handlers::create).get(handlers::list))
        .route(
            "/links/{code}",
            get(handlers::get_stats).delete(handlers::delete_link),
        )
}

pub fn redirect_router() -> Router<AppState> {
    Router::new().route("/{code}", get(handlers::redirect))
}
