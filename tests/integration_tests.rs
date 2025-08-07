use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use rust_api_docs::{create_router, database::{AppState}, config::{DatabaseConfig, DatabaseType}};

#[tokio::test]
async fn test_hello_endpoint() {
    // Initialize database for testing with SQLite in-memory
    let config = DatabaseConfig {
        db_type: DatabaseType::SQLite,
        url: "sqlite::memory:".to_string(),
        database_name: "test_db".to_string(),
    };
    let app_state = AppState::new(config).await.expect("Failed to initialize app state");
    
    let app = create_router().with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/hello")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_health_endpoint() {
    // Initialize database for testing with SQLite in-memory
    let config = DatabaseConfig {
        db_type: DatabaseType::SQLite,
        url: "sqlite::memory:".to_string(),
        database_name: "test_db".to_string(),
    };
    let app_state = AppState::new(config).await.expect("Failed to initialize app state");
    
    let app = create_router().with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_root_endpoint() {
    // Initialize database for testing with SQLite in-memory
    let config = DatabaseConfig {
        db_type: DatabaseType::SQLite,
        url: "sqlite::memory:".to_string(),
        database_name: "test_db".to_string(),
    };
    let app_state = AppState::new(config).await.expect("Failed to initialize app state");
    
    let app = create_router().with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
