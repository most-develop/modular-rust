use anyhow::Result;
use async_trait::async_trait;
use once_cell::sync::OnceCell;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::config::{DatabaseConfig, DatabaseType};
use crate::models::{User, CreateUserRequest};

// Database trait สำหรับ abstraction
#[async_trait]
pub trait DatabaseRepository: Send + Sync {
    async fn create_user(&self, user_request: CreateUserRequest) -> Result<User>;
    async fn get_user_by_id(&self, id: &str) -> Result<Option<User>>;
    async fn get_all_users(&self) -> Result<Vec<User>>;
    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> Result<Option<User>>;
    async fn delete_user(&self, id: &str) -> Result<bool>;
    async fn get_user_count(&self) -> Result<i64>;
}

// SQLite Implementation
pub struct SqliteRepository {
    pool: sqlx::SqlitePool,
}

impl SqliteRepository {
    pub async fn new(database_url: &str) -> Result<Self> {
        info!("Connecting to SQLite database: {}", database_url);
        
        let pool = sqlx::SqlitePool::connect(database_url).await?;
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;
        
        info!("SQLite database connected and migrations applied");
        
        Ok(Self { pool })
    }
}

#[async_trait]
impl DatabaseRepository for SqliteRepository {
    async fn create_user(&self, user_request: CreateUserRequest) -> Result<User> {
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
        .await?;

        info!("Created user in SQLite: {}", user.id);
        Ok(user)
    }

    async fn get_user_by_id(&self, id: &str) -> Result<Option<User>> {
        let row = sqlx::query!(
            "SELECT id, name, email, created_at, updated_at FROM users WHERE id = ?",
            id
        )
        .fetch_optional(&self.pool)
        .await?;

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

    async fn get_all_users(&self) -> Result<Vec<User>> {
        let rows = sqlx::query!(
            "SELECT id, name, email, created_at, updated_at FROM users ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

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

    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> Result<Option<User>> {
        let updated_at = chrono::Utc::now().to_rfc3339();
        
        let result = sqlx::query!(
            "UPDATE users SET name = ?, email = ?, updated_at = ? WHERE id = ?",
            user_request.name,
            user_request.email,
            updated_at,
            id
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        self.get_user_by_id(id).await
    }

    async fn delete_user(&self, id: &str) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM users WHERE id = ?", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_user_count(&self) -> Result<i64> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users")
            .fetch_one(&self.pool)
            .await?;

        Ok(row.count)
    }
}

// MongoDB Implementation
pub struct MongoRepository {
    database: mongodb::Database,
}

impl MongoRepository {
    pub async fn new(database_url: &str, database_name: &str) -> Result<Self> {
        info!("Connecting to MongoDB: {}", database_url);
        
        let client = mongodb::Client::with_uri_str(database_url).await?;
        let database = client.database(database_name);
        
        // Test connection
        database.run_command(bson::doc! {"ping": 1}).await?;
        
        info!("MongoDB connected successfully");
        
        Ok(Self { database })
    }
}

#[async_trait]
impl DatabaseRepository for MongoRepository {
    async fn create_user(&self, user_request: CreateUserRequest) -> Result<User> {
        let user = User::new(user_request.name, user_request.email);
        let collection = self.database.collection::<User>("users");
        
        collection.insert_one(&user).await?;
        
        info!("Created user in MongoDB: {}", user.id);
        Ok(user)
    }

    async fn get_user_by_id(&self, id: &str) -> Result<Option<User>> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        
        let user = collection.find_one(filter).await?;
        Ok(user)
    }

    async fn get_all_users(&self) -> Result<Vec<User>> {
        let collection = self.database.collection::<User>("users");
        
        let mut cursor = collection.find(bson::doc! {}).await?;
        let mut users = Vec::new();
        
        while cursor.advance().await? {
            users.push(cursor.deserialize_current()?);
        }
        
        Ok(users)
    }

    async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> Result<Option<User>> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        let update = bson::doc! {
            "$set": {
                "name": user_request.name,
                "email": user_request.email,
                "updated_at": chrono::Utc::now().to_rfc3339()
            }
        };
        
        let result = collection.update_one(filter.clone(), update).await?;
        
        if result.modified_count == 0 {
            return Ok(None);
        }
        
        let updated_user = collection.find_one(filter).await?;
        Ok(updated_user)
    }

    async fn delete_user(&self, id: &str) -> Result<bool> {
        let collection = self.database.collection::<User>("users");
        let filter = bson::doc! {"id": id};
        
        let result = collection.delete_one(filter).await?;
        Ok(result.deleted_count > 0)
    }

    async fn get_user_count(&self) -> Result<i64> {
        let collection = self.database.collection::<User>("users");
        let count = collection.count_documents(bson::doc! {}).await?;
        Ok(count.try_into().unwrap_or(0))
    }
}

// Singleton Database Manager
pub struct DatabaseManager {
    repository: Arc<dyn DatabaseRepository>,
}

impl DatabaseManager {
    pub async fn new(config: DatabaseConfig) -> Result<Self> {
        let repository: Arc<dyn DatabaseRepository> = match config.db_type {
            DatabaseType::SQLite => {
                let sqlite_repo = SqliteRepository::new(&config.url).await?;
                Arc::new(sqlite_repo)
            }
            DatabaseType::MongoDB => {
                let mongo_repo = MongoRepository::new(&config.url, &config.database_name).await?;
                Arc::new(mongo_repo)
            }
        };

        Ok(Self { repository })
    }

    pub fn repository(&self) -> Arc<dyn DatabaseRepository> {
        Arc::clone(&self.repository)
    }
}

// Global Singleton Instance
static DATABASE_MANAGER: OnceCell<RwLock<Option<DatabaseManager>>> = OnceCell::new();

pub async fn initialize_database(config: DatabaseConfig) -> Result<()> {
    let manager = DatabaseManager::new(config).await?;
    
    let lock = DATABASE_MANAGER.get_or_init(|| RwLock::new(None));
    let mut guard = lock.write().await;
    *guard = Some(manager);
    
    info!("Database manager initialized as singleton");
    Ok(())
}

pub async fn get_database() -> Arc<dyn DatabaseRepository> {
    let lock = DATABASE_MANAGER.get().expect("Database not initialized");
    let guard = lock.read().await;
    let manager = guard.as_ref().expect("Database manager not available");
    manager.repository()
}

// Convenience wrapper for handlers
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
    }

    pub async fn get_user_by_id(&self, id: &str) -> Result<Option<User>> {
        self.repository.get_user_by_id(id).await
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>> {
        self.repository.get_all_users().await
    }

    pub async fn update_user(&self, id: &str, user_request: CreateUserRequest) -> Result<Option<User>> {
        self.repository.update_user(id, user_request).await
    }

    pub async fn delete_user(&self, id: &str) -> Result<bool> {
        self.repository.delete_user(id).await
    }

    pub async fn get_user_count(&self) -> Result<i64> {
        self.repository.get_user_count().await
    }
}
