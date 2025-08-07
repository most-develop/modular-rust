use rust_api_docs::{config::*, database::*, error::*, models::*};

#[tokio::test]
async fn test_app_state_creation() {
    let config = DatabaseConfig {
        url: "sqlite::memory:".to_string(),
        db_type: DatabaseType::SQLite,
        database_name: "test_db".to_string(),
    };

    let app_state = AppState::new(config).await.unwrap();
    assert!(app_state.db.get_user_count().await.is_ok());
}

#[tokio::test]
async fn test_user_validation() {
    use validator::Validate;

    // Valid user
    let valid_user = CreateUserRequest {
        name: "John Doe".to_string(),
        email: "john@example.com".to_string(),
    };
    assert!(valid_user.validate().is_ok());

    // Invalid email
    let invalid_email_user = CreateUserRequest {
        name: "John Doe".to_string(),
        email: "invalid-email".to_string(),
    };
    assert!(invalid_email_user.validate().is_err());

    // Empty name
    let empty_name_user = CreateUserRequest {
        name: "".to_string(),
        email: "john@example.com".to_string(),
    };
    assert!(empty_name_user.validate().is_err());
}

#[tokio::test]
async fn test_error_conversion() {
    let app_error = AppError::UserNotFound {
        id: "123".to_string(),
    };
    
    let api_error: ApiError = app_error.into();
    assert_eq!(api_error.status_code, 404);
    assert_eq!(api_error.error, "USER_NOT_FOUND");
}

#[tokio::test]
async fn test_database_repository_interface() {
    let config = DatabaseConfig {
        url: "sqlite::memory:".to_string(),
        db_type: DatabaseType::SQLite,
        database_name: "test_db".to_string(),
    };

    let app_state = AppState::new(config).await.unwrap();
    
    // Test create user
    let create_request = CreateUserRequest {
        name: "Test User".to_string(),
        email: "test@example.com".to_string(),
    };
    
    let user = app_state.db.create_user(create_request.clone()).await.unwrap();
    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    
    // Test duplicate email
    let duplicate_result = app_state.db.create_user(create_request).await;
    assert!(matches!(duplicate_result, Err(AppError::UserAlreadyExists { .. })));
    
    // Test get user by id
    let found_user = app_state.db.get_user_by_id(&user.id).await.unwrap();
    assert!(found_user.is_some());
    
    // Test get user by email
    let found_by_email = app_state.db.get_user_by_email(&user.email).await.unwrap();
    assert!(found_by_email.is_some());
    
    // Test user exists
    let exists = app_state.db.user_exists(&user.id).await.unwrap();
    assert!(exists);
    
    // Test get all users
    let all_users = app_state.db.get_all_users().await.unwrap();
    assert_eq!(all_users.len(), 1);
    
    // Test user count
    let count = app_state.db.get_user_count().await.unwrap();
    assert_eq!(count, 1);
    
    // Test update user
    let update_request = CreateUserRequest {
        name: "Updated User".to_string(),
        email: "updated@example.com".to_string(),
    };
    let updated_user = app_state.db.update_user(&user.id, update_request).await.unwrap();
    assert!(updated_user.is_some());
    assert_eq!(updated_user.unwrap().name, "Updated User");
    
    // Test delete user
    let deleted = app_state.db.delete_user(&user.id).await.unwrap();
    assert!(deleted);
    
    // Test user no longer exists
    let exists_after_delete = app_state.db.user_exists(&user.id).await.unwrap();
    assert!(!exists_after_delete);
}

#[tokio::test]
async fn test_error_handling_for_missing_user() {
    let config = DatabaseConfig {
        url: "sqlite::memory:".to_string(),
        db_type: DatabaseType::SQLite,
        database_name: "test_db".to_string(),
    };

    let app_state = AppState::new(config).await.unwrap();
    
    // Test update non-existent user
    let update_request = CreateUserRequest {
        name: "Test".to_string(),
        email: "test@example.com".to_string(),
    };
    
    let result = app_state.db.update_user("non-existent-id", update_request).await;
    assert!(matches!(result, Err(AppError::UserNotFound { .. })));
    
    // Test delete non-existent user
    let deleted = app_state.db.delete_user("non-existent-id").await.unwrap();
    assert!(!deleted);
}
