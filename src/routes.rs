use axum::{
    routing::{get, post, put, delete},
    Router,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::database::AppState;
use crate::handlers::{hello, health, root, create_user, get_users, get_user_by_id, update_user, delete_user};
use crate::models::{HelloResponse, HealthResponse, User, CreateUserRequest, UsersResponse};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::hello,
        crate::handlers::health,
        crate::handlers::root,
        crate::handlers::create_user,
        crate::handlers::get_users,
        crate::handlers::get_user_by_id,
        crate::handlers::update_user,
        crate::handlers::delete_user,
    ),
    components(schemas(HelloResponse, HealthResponse, User, CreateUserRequest, UsersResponse)),
    tags(
        (name = "greetings", description = "Greeting endpoints"),
        (name = "system", description = "System and health endpoints"),
        (name = "users", description = "User management endpoints")
    ),
    info(
        title = "Rust API Documentation",
        version = "1.0.0",
        description = "A simple REST API built with Rust and Axum with pluggable database (SQLite/MongoDB)",
        contact(
            name = "API Support",
            email = "support@example.com"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    servers(
        (url = "http://localhost:3000", description = "Local development server"),
        (url = "https://api.example.com", description = "Production server")
    )
)]
pub struct ApiDoc;

pub fn create_router() -> Router<AppState> {
    Router::new()
        // System routes
        .route("/", get(root))
        .route("/health", get(health))
        .route("/hello", get(hello))
        // User routes
        .route("/users", post(create_user))
        .route("/users", get(get_users))
        .route("/users/:id", get(get_user_by_id))
        .route("/users/:id", put(update_user))
        .route("/users/:id", delete(delete_user))
        // API documentation
        .merge(
            SwaggerUi::new("/docs")
                .url("/api-doc/openapi.json", ApiDoc::openapi())
        )
}
