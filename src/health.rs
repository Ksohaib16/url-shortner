use crate::state::AppState;
use axum::{Router, routing::get};

async fn health() -> &'static str {
    "OK"
}

pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health))
}
