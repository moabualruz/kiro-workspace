mod application;
mod domain;
mod infrastructure;
mod interfaces;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize database
    let database_url = std::env::var("DATABASE_URL")?;
    let pool = Arc::new(sqlx::PgPool::connect(&database_url).await?);

    // Build application state
    let app_state = infrastructure::AppState::new(pool.clone());

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    // Build router
    let app = Router::new()
        .route("/", get(|| async { "Rust Axum Hexagonal Architecture API" }))
        .route("/health", get(|| async { "OK" }))
        .nest("/api/tasks", interfaces::http::task_routes())
        .with_state(app_state)
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
