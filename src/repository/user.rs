use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::model::{User, CreateUser, UpdateUser};

/// User Repository
pub struct UserRepository;

impl UserRepository {
    /// Find user by ID
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, created_at, updated_at FROM users WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    /// Find user by email
    pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, created_at, updated_at FROM users WHERE email = $1"
        )
        .bind(email)
        .fetch_optional(pool)
        .await
    }

    /// Create new user
    pub async fn create(pool: &PgPool, create_user: CreateUser, password_hash: String) -> Result<User, sqlx::Error> {
        let now = Utc::now();
        let id = Uuid::new_v4();

        sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (id, email, password_hash, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, email, password_hash, created_at, updated_at
            "#
        )
        .bind(id)
        .bind(&create_user.email)
        .bind(&password_hash)
        .bind(now)
        .bind(now)
        .fetch_one(pool)
        .await
    }

    /// Update user
    pub async fn update(pool: &PgPool, id: Uuid, update_user: UpdateUser, password_hash: Option<String>) -> Result<Option<User>, sqlx::Error> {
        let now = Utc::now();
        
        // Build update query based on provided fields
        match (update_user.email.as_ref(), password_hash.as_ref()) {
            (Some(email), Some(hash)) => {
                // Update email and password
                sqlx::query_as::<_, User>(
                    r#"
                    UPDATE users 
                    SET email = $1, password_hash = $2, updated_at = $3 
                    WHERE id = $4 
                    RETURNING id, email, password_hash, created_at, updated_at
                    "#
                )
                .bind(email)
                .bind(hash)
                .bind(now)
                .bind(id)
                .fetch_optional(pool)
                .await
            }
            (Some(email), None) => {
                // Update email only
                sqlx::query_as::<_, User>(
                    r#"
                    UPDATE users 
                    SET email = $1, updated_at = $2 
                    WHERE id = $3 
                    RETURNING id, email, password_hash, created_at, updated_at
                    "#
                )
                .bind(email)
                .bind(now)
                .bind(id)
                .fetch_optional(pool)
                .await
            }
            (None, Some(hash)) => {
                // Update password only
                sqlx::query_as::<_, User>(
                    r#"
                    UPDATE users 
                    SET password_hash = $1, updated_at = $2 
                    WHERE id = $3 
                    RETURNING id, email, password_hash, created_at, updated_at
                    "#
                )
                .bind(hash)
                .bind(now)
                .bind(id)
                .fetch_optional(pool)
                .await
            }
            (None, None) => {
                // Update updated_at only
                sqlx::query_as::<_, User>(
                    r#"
                    UPDATE users 
                    SET updated_at = $1 
                    WHERE id = $2 
                    RETURNING id, email, password_hash, created_at, updated_at
                    "#
                )
                .bind(now)
                .bind(id)
                .fetch_optional(pool)
                .await
            }
        }
    }

    /// Delete user
    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// List all users (paginated)
    pub async fn list(pool: &PgPool, limit: i64, offset: i64) -> Result<Vec<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, created_at, updated_at FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
    }

    /// Check if email already exists
    pub async fn email_exists(pool: &PgPool, email: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)"
        )
        .bind(email)
        .fetch_one(pool)
        .await?;

        Ok(result)
    }
}

