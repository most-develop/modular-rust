use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub error: String,
    pub message: String,
    pub status_code: u16,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("MongoDB error: {0}")]
    MongoDB(#[from] mongodb::error::Error),
    
    #[error("User not found with id: {id}")]
    UserNotFound { id: String },
    
    #[error("User with email {email} already exists")]
    UserAlreadyExists { email: String },
    
    #[error("Invalid email format: {email}")]
    InvalidEmail { email: String },
    
    #[error("Validation error: {message}")]
    Validation { message: String },
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Internal server error: {0}")]
    Internal(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "API Error: {} - {}", self.error, self.message)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status_code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        
        (status, Json(self)).into_response()
    }
}

impl From<AppError> for ApiError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::UserNotFound { .. } => {
                Self::new("USER_NOT_FOUND", &err.to_string(), StatusCode::NOT_FOUND)
            }
            AppError::UserAlreadyExists { .. } => {
                Self::new("USER_ALREADY_EXISTS", &err.to_string(), StatusCode::CONFLICT)
            }
            AppError::InvalidEmail { .. } | AppError::Validation { .. } => {
                Self::new("VALIDATION_ERROR", &err.to_string(), StatusCode::BAD_REQUEST)
            }
            AppError::Database(_) | AppError::MongoDB(_) => {
                Self::new("DATABASE_ERROR", "An internal database error occurred", StatusCode::INTERNAL_SERVER_ERROR)
            }
            AppError::Config(_) => {
                Self::new("CONFIGURATION_ERROR", &err.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
            }
            AppError::Internal(_) => {
                Self::new("INTERNAL_SERVER_ERROR", &err.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}

impl ApiError {
    pub fn new(error: &str, message: &str, status_code: StatusCode) -> Self {
        Self {
            error: error.to_string(),
            message: message.to_string(),
            status_code: status_code.as_u16(),
        }
    }

    pub fn internal_server_error(message: &str) -> Self {
        Self::new("INTERNAL_SERVER_ERROR", message, StatusCode::INTERNAL_SERVER_ERROR)
    }

    pub fn bad_request(message: &str) -> Self {
        Self::new("BAD_REQUEST", message, StatusCode::BAD_REQUEST)
    }

    pub fn not_found(message: &str) -> Self {
        Self::new("NOT_FOUND", message, StatusCode::NOT_FOUND)
    }

    pub fn conflict(message: &str) -> Self {
        Self::new("CONFLICT", message, StatusCode::CONFLICT)
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
pub type AppResult<T> = Result<T, AppError>;
