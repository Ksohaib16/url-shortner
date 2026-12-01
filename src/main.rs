use crate::{config::Config, links::redirect_router, state::AppState};
use axum::Router;
use tokio::net::TcpListener;

mod config;
mod error;
mod health;
mod links;
mod state;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let state = AppState::new();

    let app = Router::new()
        .nest("/api", links::api_router())
        .merge(health::router())
        .merge(redirect_router())
        .with_state(state);

    let listener = TcpListener::bind(&config.address).await.unwrap();

    println!("running on {}", config.address);

    axum::serve(listener, app).await.unwrap();
}
