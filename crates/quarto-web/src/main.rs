/// quarto-web: HTTP server entry point.
///
/// Starts an Axum web server that:
///   - Serves the REST game API under `/api/`
///   - Serves the static frontend from `./static/`
///   - Logs all requests via `tower-http`
///
/// ## Environment variables
///
/// | Variable    | Default      | Description                  |
/// |-------------|--------------|------------------------------|
/// | `QUARTO_HOST` | `127.0.0.1` | Bind address                |
/// | `QUARTO_PORT` | `3000`      | Bind port                   |
/// | `RUST_LOG`    | `info`      | Log level filter            |
/// 
mod api;
mod handlers;
mod store;

use axum::{
    routing::{delete, get, post},
    Router,
};
use log::info;
use store::Store;
use tower_http::{cors::CorsLayer, services::ServeDir};

#[tokio::main]
async fn main() {
    // Initialise logger — respects RUST_LOG env var, defaults to "info".
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let host = std::env::var("QUARTO_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("QUARTO_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{host}:{port}");

    let store = Store::new();

    // API router
    let api_router = Router::new()
        .route("/games", post(handlers::create_game))
        .route("/games/{id}", get(handlers::get_game))
        .route("/games/{id}", delete(handlers::delete_game))
        .route("/games/choose", post(handlers::choose_piece))
        .route("/games/place", post(handlers::place_piece))
        .route("/health", get(handlers::health))
        .with_state(store)
        // Allow the frontend (potentially on a different port during dev) to
        // call the API. In production both are served from the same origin.
        .layer(CorsLayer::permissive());

    // Root router: API under /api, static files at /
    let app = Router::new()
        .nest("/api", api_router)
        .fallback_service(ServeDir::new(concat!(env!("CARGO_MANIFEST_DIR"), "/static")));

    info!("Quarto server listening on http://{addr}");
    info!("Open http://{addr} in your browser to play.");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("server error");
}
