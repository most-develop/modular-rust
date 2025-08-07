mod config;
mod database;
mod error;
mod handlers;
mod middleware;
mod models;
mod routes;

use anyhow::Result;
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use database::{AppState, initialize_database};
use routes::create_router;

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = Config::from_env();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug,tower_http=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting {} v{}", config.app.name, config.app.version);
    info!("Log level: {}", config.app.log_level);
    info!("Database type: {:?}", config.database.db_type);
    info!("Database URL: {}", config.database.url);

    // Create application state with dependency injection
    let app_state = match AppState::new(config.database.clone()).await {
        Ok(state) => {
            info!("✅ Application state initialized successfully");
            state
        }
        Err(e) => {
            error!("❌ Failed to initialize application state: {}", e);
            return Err(e.into());
        }
    };

    // Initialize legacy database singleton for backward compatibility
    if let Err(e) = initialize_database(config.database.clone()).await {
        error!("❌ Failed to initialize legacy database: {}", e);
        return Err(e.into());
    }

    // Create application router with state
    let app = create_router().with_state(app_state);

    // Start the server
    let listener = match tokio::net::TcpListener::bind(&config.server_address()).await {
        Ok(listener) => {
            info!("🚀 Server listening on http://{}", config.server_address());
            info!("📖 API Documentation: http://{}/docs", config.server_address());
            info!("🩺 Health Check: http://{}/health", config.server_address());
            info!("👥 Users API: http://{}/users", config.server_address());
            info!("🔄 Database: {:?} ready for connections", config.database.db_type);
            listener
        }
        Err(e) => {
            error!("Failed to bind to {}: {}", config.server_address(), e);
            return Err(e.into());
        }
    };

    // Start the server
    if let Err(e) = axum::serve(listener, app).await {
        error!("Server error: {}", e);
        return Err(e.into());
    }

    Ok(())
}
