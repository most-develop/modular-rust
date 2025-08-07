use anyhow::Result;
use async_trait::async_trait;
use once_cell::sync::OnceCell;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::config::{DatabaseConfig, DatabaseType};
use crate::models::{User, CreateUserRequest};
use crate::error::{AppError, AppResult};

// Database trait สำหรับ abstraction
#[async_trait]
pub trait DatabaseRepository: Send + Sync {
    async fn create_user(&self, user_request: CreateUserRequest) -> AppResult<User>;
    async fn get_user_by_id(&self, id: &str) -> AppResult<Option<User>>;
    async fn get_user_by_email(&self, email: &str) -> AppResult<Option<User>>;
    async fn get_all_users(&self) -> AppResult<Vec<User>>;
    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> AppResult<Option<User>>;
    async fn delete_user(&self, id: &str) -> AppResult<bool>;
    async fn get_user_count(&self) -> AppResult<i64>;
    async fn user_exists(&self, id: &str) -> AppResult<bool>;
}

// Application State for Dependency Injection
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<dyn DatabaseRepository>,
    pub config: DatabaseConfig,
}

impl AppState {
    pub async fn new(config: DatabaseConfig) -> AppResult<Self> {
        let db = create_database_repository(&config).await?;
        Ok(Self { 
            db: Arc::new(db), 
            config 
        })
    }
}

// Factory function to create database repository
async fn create_database_repository(config: &DatabaseConfig) -> AppResult<Box<dyn DatabaseRepository>> {
    match config.db_type {
        DatabaseType::SQLite => {
            let sqlite_repo = SqliteRepository::new(&config.url).await?;
            Ok(Box::new(sqlite_repo))
        }
        DatabaseType::MongoDB => {
            let mongo_repo = MongoRepository::new(&config.url, &config.database_name).await?;
            Ok(Box::new(mongo_repo))
        }
    }
}

// SQLite Implementation
pub struct SqliteRepository {
    pool: sqlx::SqlitePool,
}

impl SqliteRepository {
    pub async fn new(database_url: &str) -> AppResult<Self> {
        info!("Connecting to SQLite database: {}", database_url);
        
        let pool = sqlx::SqlitePool::connect(database_url).await
            .map_err(AppError::Database)?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await
            .map_err(AppError::Database)?;
        
        info!("SQLite database connected and migrations applied");
        
        Ok(Self { pool })
    }
}

#[async_trait]
impl DatabaseRepository for SqliteRepository {
    async fn create_user(&self, user_request: CreateUserRequest) -> AppResult<User> {
        // Check if user with email already exists
        if let Some(_) = self.get_user_by_email(&user_request.email).await? {
            return Err(AppError::UserAlreadyExists { 
                email: user_request.email 
            });
        }

        let user = User::new(user_request.name, user_request.email);
        
        sqlx::query!(
            "INSERT INTO users (id, name, email, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            user.id,
            user.name,
            user.email,
            user.created_at,
            user.updated_at
        )
        .execute(&self.pool)
        .await
        .map_err(AppError::Database)?;

        info!("Created user in SQLite: {}", user.id);
        Ok(user)
    }

    async fn get_user_by_id(&self, id: &str) -> AppResult<Option<User>> {
        let row = sqlx::query!(
            "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::Database)?;

        match row {
            Some(row) => {
                let user = User {
                    _id: None,
                    id: row.id,
                    name: row.name,
                    email: row.email,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                };
                Ok(Some(user))
            }
            None => Ok(None),
        }
    }

    async fn get_user_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let row = sqlx::query!(
            "SELECT id, name, email, created_at, updated_at FROM users WHERE email = ?",
            email
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::Database)?;

        match row {
            Some(row) => {
                let user = User {
                    _id: None,
                    id: row.id,
                    name: row.name,
                    email: row.email,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                };
                Ok(Some(user))
            }
            None => Ok(None),
        }
    }

    async fn get_all_users(&self) -> AppResult<Vec<User>> {
        let rows = sqlx::query!(
            "SELECT id, name, email, created_at, updated_at FROM users ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::Database)?;

        let users = rows
            .into_iter()
            .map(|row| User {
                _id: None,
                id: row.id,
                name: row.name,
                email: row.email,
                created_at: row.created_at,
                updated_at: row.updated_at,
            })
            .collect();

        Ok(users)
    }

    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> AppResult<Option<User>> {
        // Check if user exists
        if !self.user_exists(id).await? {
            return Err(AppError::UserNotFound { id: id.to_string() });
        }

        let updated_at = chrono::Utc::now().to_rfc3339();
        
        sqlx::query!(
            "UPDATE users SET name = ?, email = ?, updated_at = ? WHERE id = ?",
            user_request.name,
            user_request.email,
            updated_at,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(AppError::Database)?;

        self.get_user_by_id(id).await
    }

    async fn delete_user(&self, id: &str) -> AppResult<bool> {
        let result = sqlx::query!("DELETE FROM users WHERE id = ?", id)
            .execute(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_user_count(&self) -> AppResult<i64> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(row.count)
    }

    async fn user_exists(&self, id: &str) -> AppResult<bool> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users WHERE id = ?", id)
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(row.count > 0)
    }
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_user_count(&self) -> AppResult<i64> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(row.count)
    }

    async fn user_exists(&self, id: &str) -> AppResult<bool> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users WHERE id = ?", id)
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::Database)?;

        Ok(row.count > 0)
    }
}

// MongoDB Implementation
pub struct MongoRepository {
    database: mongodb::Database,
}

impl MongoRepository {
    pub async fn new(database_url: &str, database_name: &str) -> AppResult<Self> {
        info!("Connecting to MongoDB: {}", database_url);
        
        let client = mongodb::Client::with_uri_str(database_url).await
            .map_err(AppError::MongoDB)?;
        let database = client.database(database_name);
        
        // Test connection
        database.run_command(bson::doc! {"ping": 1}).await
            .map_err(AppError::MongoDB)?;
        
        info!("MongoDB connected successfully");
        
        Ok(Self { database })
    }
}

#[async_trait]
impl DatabaseRepository for MongoRepository {
    async fn create_user(&self, user_request: CreateUserRequest) -> AppResult<User> {
        // Check if user with email already exists
        if let Some(_) = self.get_user_by_email(&user_request.email).await? {
            return Err(AppError::UserAlreadyExists { 
                email: user_request.email 
            });
        }

        let user = User::new(user_request.name, user_request.email);
        let collection = self.database.collection::<User>("users");
        
        collection.insert_one(&user).await
            .map_err(AppError::MongoDB)?;
        
        info!("Created user in MongoDB: {}", user.id);
        Ok(user)
    }

    async fn get_user_by_id(&self, id: &str) -> AppResult<Option<User>> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        
        let user = collection.find_one(filter).await
            .map_err(AppError::MongoDB)?;
        Ok(user)
    }

    async fn get_user_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"email": email};
        
        let user = collection.find_one(filter).await
            .map_err(AppError::MongoDB)?;
        Ok(user)
    }

    async fn get_all_users(&self) -> AppResult<Vec<User>> {
        let collection = self.database.collection::<User>("users");
        
        let mut cursor = collection.find(bson::doc! {}).await
            .map_err(AppError::MongoDB)?;
        let mut users = Vec::new();
        
        while cursor.advance().await.map_err(AppError::MongoDB)? {
            users.push(cursor.deserialize_current().map_err(AppError::MongoDB)?);
        }
        
        Ok(users)
    }

    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> AppResult<Option<User>> {
        // Check if user exists
        if !self.user_exists(id).await? {
            return Err(AppError::UserNotFound { id: id.to_string() });
        }

        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        let update = bson::doc! {
            "$set": {
                "name": user_request.name,
                "email": user_request.email,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }
        };
        
        collection.update_one(filter.clone(), update).await
            .map_err(AppError::MongoDB)?;
        
        let updated_user = collection.find_one(filter).await
            .map_err(AppError::MongoDB)?;
        Ok(updated_user)
    }

    async fn delete_user(&self, id: &str) -> AppResult<bool> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        
        let result = collection.delete_one(filter).await
            .map_err(AppError::MongoDB)?;
        Ok(result.deleted_count > 0)
    }

    async fn get_user_count(&self) -> AppResult<i64> {
        let collection = self.database.collection::<User>("users");
        let count = collection.count_documents(bson::doc! {}).await
            .map_err(AppError::MongoDB)?;
        Ok(count.try_into().unwrap_or(0))
    }

    async fn user_exists(&self, id: &str) -> AppResult<bool> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        let count = collection.count_documents(filter).await
            .map_err(AppError::MongoDB)?;
        Ok(count > 0)
    }
}

// Legacy compatibility - will be removed in future versions
// Keep for backward compatibility during transition
static DATABASE_MANAGER: OnceCell<RwLock<Option<Arc<dyn DatabaseRepository>>>> = OnceCell::new();

pub async fn initialize_database(config: DatabaseConfig) -> AppResult<()> {
    let db = create_database_repository(&config).await?;
    
    let lock = DATABASE_MANAGER.get_or_init(|| RwLock::new(None));
    let mut guard = lock.write().await;
    *guard = Some(Arc::new(db));
    
    info!("Database initialized for backward compatibility");
    Ok(())
}

pub async fn get_database() -> Arc<dyn DatabaseRepository> {
    let lock = DATABASE_MANAGER.get().expect("Database not initialized");
    let guard = lock.read().await;
    guard.as_ref().expect("Database not available").clone()
}

// Legacy wrapper - deprecated, use AppState instead
#[derive(Clone)]
pub struct Database {
    repository: Arc<dyn DatabaseRepository>,
}

impl Database {
    pub async fn get_instance() -> Self {
        let repository = get_database().await;
        Self { repository }
    }

    pub async fn create_user(&self, user_request: CreateUserRequest) -> Result<User> {
        self.repository.create_user(user_request).await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }

    pub async fn get_user_by_id(&self, id: &str) -> Result<Option<User>> {
        self.repository.get_user_by_id(id).await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>> {
        self.repository.get_all_users().await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }

    pub async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> Result<Option<User>> {
        self.repository.update_user(id, user_request).await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }

    pub async fn delete_user(&self, id: &str) -> Result<bool> {
        self.repository.delete_user(id).await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }

    pub async fn get_user_count(&self) -> Result<i64> {
        self.repository.get_user_count().await
            .map_err(|e| anyhow::anyhow!(e.to_string()))
    }
}
