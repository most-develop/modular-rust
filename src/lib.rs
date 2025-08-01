pub mod config;
pub mod database;
pub mod error;
pub mod handlers;
pub mod models;
pub mod routes;

pub use config::{Config, DatabaseType};
pub use database::{Database, initialize_database};
pub use error::{ApiError, ApiResult};
pub use routes::create_router;
