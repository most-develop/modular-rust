use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HelloResponse {
    /// A greeting message
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Service status
    pub status: String,
    /// Application version
    pub version: String,
    /// Timestamp
    pub timestamp: String,
    /// Total users in database
    pub user_count: i64,
    /// Database type being used
    pub database_type: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct User {
    /// Unique user identifier
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub _id: Option<bson::oid::ObjectId>, // For MongoDB
    /// Unique user identifier (used for both SQL and NoSQL)
    pub id: String,
    /// User's full name
    pub name: String,
    /// User's email address
    pub email: String,
    /// When the user was created
    pub created_at: String,
    /// When the user was last updated
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Validate, Clone)]
pub struct CreateUserRequest {
    /// User's full name
    #[validate(length(min = 1, max = 100, message = "Name must be between 1 and 100 characters"))]
    pub name: String,
    /// User's email address
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UsersResponse {
    /// List of users
    pub users: Vec<User>,
    /// Total count
    pub total: usize,
    /// Database type
    pub database_type: String,
}

impl HelloResponse {
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

impl HealthResponse {
    pub fn new(user_count: i64) -> Self {
        let db_type = std::env::var("DATABASE_TYPE").unwrap_or_else(|_| "sqlite".to_string());
        Self {
            status: "healthy".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            user_count,
            database_type: db_type,
        }
    }
}

impl User {
    pub fn new(name: String, email: String) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            _id: None, // Will be set by MongoDB
            id: Uuid::new_v4().to_string(),
            name,
            email,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

impl UsersResponse {
    pub fn new(users: Vec<User>) -> Self {
        let db_type = std::env::var("DATABASE_TYPE").unwrap_or_else(|_| "sqlite".to_string());
        let total = users.len();
        Self { 
            users, 
            total, 
            database_type: db_type 
        }
    }
}
