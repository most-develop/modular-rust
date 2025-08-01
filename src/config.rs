use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[allow(dead_code)]
    pub server: ServerConfig,
    pub app: AppConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    #[allow(dead_code)]
    pub host: String,
    #[allow(dead_code)]
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub version: String,
    #[allow(dead_code)]
    pub log_level: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub db_type: DatabaseType,
    pub database_name: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum DatabaseType {
    #[serde(rename = "sqlite")]
    SQLite,
    #[serde(rename = "mongodb")]
    MongoDB,
}

impl std::str::FromStr for DatabaseType {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "sqlite" => Ok(DatabaseType::SQLite),
            "mongodb" => Ok(DatabaseType::MongoDB),
            _ => Err("Invalid database type. Use 'sqlite' or 'mongodb'"),
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        let db_type_str = env::var("DATABASE_TYPE").unwrap_or_else(|_| "sqlite".to_string());
        let db_type = db_type_str.parse().unwrap_or(DatabaseType::SQLite);
        
        let default_url = match db_type {
            DatabaseType::SQLite => "sqlite:app.db".to_string(),
            DatabaseType::MongoDB => "mongodb://localhost:27017".to_string(),
        };

        Self {
            server: ServerConfig {
                host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("PORT")
                    .unwrap_or_else(|_| "3000".to_string())
                    .parse()
                    .unwrap_or(3000),
            },
            app: AppConfig {
                name: env!("CARGO_PKG_NAME").to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                log_level: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            },
            database: DatabaseConfig {
                url: env::var("DATABASE_URL").unwrap_or(default_url),
                db_type,
                database_name: env::var("DATABASE_NAME").unwrap_or_else(|_| "rust_api_docs".to_string()),
            },
        }
    }

    #[allow(dead_code)]
    pub fn server_address(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}
