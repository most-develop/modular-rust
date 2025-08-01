mod config;
mod database;
mod error;
mod handlers;
mod models;
mod routes;

use anyhow::Result;
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use database::initialize_database;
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

    // Initialize database singleton
    match initialize_database(config.database.clone()).await {
        Ok(_) => {
            info!("✅ Database singleton initialized successfully");
        }
        Err(e) => {
            error!("❌ Failed to initialize database: {}", e);
            return Err(e);
        }
    }

    // Create application router
    let app = create_router();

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
