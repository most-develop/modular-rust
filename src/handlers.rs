use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use tracing::info;

use crate::database::Database;
use crate::error::ApiResult;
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
pub async fn health() -> ApiResult<Json<HealthResponse>> {
    info!("Health check endpoint called");
    
    let db = Database::get_instance().await;
    let user_count = db.get_user_count().await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Database error: {}", e)))?;
    
    let response = HealthResponse::new(user_count);
    Ok(Json(response))
}

/// Root endpoint
#[utoipa::path(
    get,
    path = "/",
    responses(
        (status = 200, description = "API Information", body = HelloResponse)
    ),
    tag = "system"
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
        (status = 400, description = "Invalid request")
    ),
    tag = "users"
)]
pub async fn create_user(
    Json(user_request): Json<CreateUserRequest>,
) -> ApiResult<(StatusCode, Json<User>)> {
    info!("Creating user: {}", user_request.name);
    
    let db = Database::get_instance().await;
    let user = db.create_user(user_request).await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Failed to create user: {}", e)))?;
    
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
pub async fn get_users() -> ApiResult<Json<UsersResponse>> {
    info!("Getting all users");
    
    let db = Database::get_instance().await;
    let users = db.get_all_users().await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Failed to get users: {}", e)))?;
    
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
    Path(id): Path<String>,
) -> ApiResult<Json<User>> {
    info!("Getting user by ID: {}", id);
    
    let db = Database::get_instance().await;
    let user = db.get_user_by_id(&id).await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Database error: {}", e)))?;
    
    match user {
        Some(user) => Ok(Json(user)),
        None => Err(crate::error::ApiError::not_found(&format!("User with ID {} not found", id))),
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
        (status = 404, description = "User not found")
    ),
    tag = "users"
)]
pub async fn update_user(
    Path(id): Path<String>,
    Json(user_request): Json<CreateUserRequest>,
) -> ApiResult<Json<User>> {
    info!("Updating user: {}", id);
    
    let db = Database::get_instance().await;
    let user = db.update_user(&id, user_request).await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Failed to update user: {}", e)))?;
    
    match user {
        Some(user) => Ok(Json(user)),
        None => Err(crate::error::ApiError::not_found(&format!("User with ID {} not found", id))),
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
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    info!("Deleting user: {}", id);
    
    let db = Database::get_instance().await;
    let deleted = db.delete_user(&id).await
        .map_err(|e| crate::error::ApiError::internal_server_error(&format!("Failed to delete user: {}", e)))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(crate::error::ApiError::not_found(&format!("User with ID {} not found", id)))
    }
}
