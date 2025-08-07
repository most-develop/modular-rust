// Lambda version of the main application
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

    // Initialize tracing for Lambda
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Lambda function: {} v{}", config.app.name, config.app.version);
    info!("Database type: {:?}", config.database.db_type);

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

    // Check if running on Lambda or locally
    if std::env::var("AWS_LAMBDA_RUNTIME_API").is_ok() {
        info!("🚀 Starting Lambda runtime");
        // For actual Lambda deployment, you would use lambda_runtime here
        // This is a placeholder for now
        todo!("Use proper lambda_runtime integration for actual AWS deployment");
    } else {
        info!("🚀 Starting local server for Lambda testing");
        let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
        
        info!("🚀 Lambda test server listening on http://0.0.0.0:3000");
        info!("📖 API Documentation: http://0.0.0.0:3000/docs");
        info!("🩺 Health Check: http://0.0.0.0:3000/health");
        info!("🔄 Database: {:?} ready for connections", config.database.db_type);
        
        if let Err(e) = axum::serve(listener, app).await {
            error!("Server error: {}", e);
            return Err(e.into());
        }
    }

    Ok(())
}
