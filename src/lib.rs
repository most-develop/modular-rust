pub mod config;
pub mod database;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod routes;

pub use config::{Config, DatabaseType};
pub use database::{Database, AppState, initialize_database};
pub use error::{ApiError, ApiResult, AppError, AppResult};
pub use middleware::ValidatedJson;
pub use routes::create_router;
