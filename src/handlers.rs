use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use tracing::info;

use crate::database::AppState;
use crate::error::{ApiResult, AppError};
use crate::middleware::ValidatedJson;
use crate::models::{HelloResponse, HealthResponse, User, CreateUserRequest, UsersResponse};

/// Say Hello endpoint
#[utoipa::path(
    get,
    path = "/hello",
    responses(
        (status = 200, description = "Say Hello", body = HelloResponse)
    ),
    tag = "greetings"
)]
pub async fn hello() -> ApiResult<Json<HelloResponse>> {
    info!("Hello endpoint called");
    
    let response = HelloResponse::new("Hello from Rust API!".to_string());
    Ok(Json(response))
}

/// Health check endpoint
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Health check", body = HealthResponse)
    ),
    tag = "system"
)]
pub async fn health(State(state): State<AppState>) -> ApiResult<Json<HealthResponse>> {
    info!("Health check endpoint called");
    
    let user_count = state.db.get_user_count().await?;
    let response = HealthResponse::new(user_count);
    Ok(Json(response))
}

/// Root endpoint
#[utoipa::path(
    get,
    path = "/",
    responses(
        (status = 200, description = "Root endpoint", body = HelloResponse)
    ),
    tag = "greetings"
)]
pub async fn root() -> ApiResult<Json<HelloResponse>> {
    info!("Root endpoint called");
    
    let response = HelloResponse::new(
        "🦀 Rust API Documentation Server - Go to /docs for Swagger UI".to_string()
    );
    Ok(Json(response))
}

/// Create a new user
#[utoipa::path(
    post,
    path = "/users",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created successfully", body = User),
        (status = 400, description = "Invalid request"),
        (status = 409, description = "User already exists")
    ),
    tag = "users"
)]
pub async fn create_user(
    State(state): State<AppState>,
    ValidatedJson(user_request): ValidatedJson<CreateUserRequest>,
) -> ApiResult<(StatusCode, Json<User>)> {
    info!("Creating user: {}", user_request.name);
    
    let user = state.db.create_user(user_request).await?;
    
    Ok((StatusCode::CREATED, Json(user)))
}

/// Get all users
#[utoipa::path(
    get,
    path = "/users",
    responses(
        (status = 200, description = "List of users", body = UsersResponse)
    ),
    tag = "users"
)]
pub async fn get_users(State(state): State<AppState>) -> ApiResult<Json<UsersResponse>> {
    info!("Getting all users");
    
    let users = state.db.get_all_users().await?;
    
    let response = UsersResponse::new(users);
    Ok(Json(response))
}

/// Get user by ID
#[utoipa::path(
    get,
    path = "/users/{id}",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User found", body = User),
        (status = 404, description = "User not found")
    ),
    tag = "users"
)]
pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<User>> {
    info!("Getting user by ID: {}", id);
    
    match state.db.get_user_by_id(&id).await? {
        Some(user) => Ok(Json(user)),
        None => Err(AppError::UserNotFound { id }.into()),
    }
}

/// Update user by ID
#[utoipa::path(
    put,
    path = "/users/{id}",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    request_body = CreateUserRequest,
    responses(
        (status = 200, description = "User updated successfully", body = User),
        (status = 400, description = "Invalid request"),
        (status = 404, description = "User not found")
    ),
    tag = "users"
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ValidatedJson(user_request): ValidatedJson<CreateUserRequest>,
) -> ApiResult<Json<User>> {
    info!("Updating user: {}", id);
    
    match state.db.update_user(&id, user_request).await? {
        Some(user) => Ok(Json(user)),
        None => Err(AppError::UserNotFound { id }.into()),
    }
}

/// Delete user by ID
#[utoipa::path(
    delete,
    path = "/users/{id}",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found")
    ),
    tag = "users"
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    info!("Deleting user: {}", id);
    
    let deleted = state.db.delete_user(&id).await?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::UserNotFound { id }.into())
    }
}
