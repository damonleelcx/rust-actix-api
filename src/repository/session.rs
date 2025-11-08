use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::model::{Session, CreateSession};

/// Session Repository
pub struct SessionRepository;

impl SessionRepository {
    /// Find session by ID
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Session>, sqlx::Error> {
        sqlx::query_as::<_, Session>(
            "SELECT id, user_id, token, expires_at, created_at FROM sessions WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    /// Find session by token
    pub async fn find_by_token(pool: &PgPool, token: &str) -> Result<Option<Session>, sqlx::Error> {
        sqlx::query_as::<_, Session>(
            "SELECT id, user_id, token, expires_at, created_at FROM sessions WHERE token = $1"
        )
        .bind(token)
        .fetch_optional(pool)
        .await
    }

    /// Find all sessions by user ID
    pub async fn find_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<Vec<Session>, sqlx::Error> {
        sqlx::query_as::<_, Session>(
            "SELECT id, user_id, token, expires_at, created_at FROM sessions WHERE user_id = $1 ORDER BY created_at DESC"
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
    }

    /// Find session by user ID and token
    pub async fn find_by_user_and_token(pool: &PgPool, user_id: Uuid, token: &str) -> Result<Option<Session>, sqlx::Error> {
        sqlx::query_as::<_, Session>(
            "SELECT id, user_id, token, expires_at, created_at FROM sessions WHERE user_id = $1 AND token = $2"
        )
        .bind(user_id)
        .bind(token)
        .fetch_optional(pool)
        .await
    }

    /// Create new session
    pub async fn create(pool: &PgPool, create_session: CreateSession) -> Result<Session, sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query_as::<_, Session>(
            r#"
            INSERT INTO sessions (id, user_id, token, expires_at, created_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, user_id, token, expires_at, created_at
            "#
        )
        .bind(id)
        .bind(create_session.user_id)
        .bind(&create_session.token)
        .bind(create_session.expires_at)
        .bind(now)
        .fetch_one(pool)
        .await
    }

    /// Delete session
    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM sessions WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Delete session by token
    pub async fn delete_by_token(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(token)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Delete all sessions for a user
    pub async fn delete_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<u64, sqlx::Error> {
        let result = sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(user_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// Delete expired sessions
    pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
        let now = Utc::now();
        let result = sqlx::query("DELETE FROM sessions WHERE expires_at < $1")
            .bind(now)
            .execute(pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// Check if session is valid (not expired)
    pub async fn is_valid(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
        let now = Utc::now();
        let result = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM sessions WHERE token = $1 AND expires_at > $2)"
        )
        .bind(token)
        .bind(now)
        .fetch_one(pool)
        .await?;

        Ok(result)
    }

    /// Update session expiration time
    pub async fn update_expires_at(pool: &PgPool, id: Uuid, expires_at: DateTime<Utc>) -> Result<Option<Session>, sqlx::Error> {
        sqlx::query_as::<_, Session>(
            r#"
            UPDATE sessions 
            SET expires_at = $1 
            WHERE id = $2 
            RETURNING id, user_id, token, expires_at, created_at
            "#
        )
        .bind(expires_at)
        .bind(id)
        .fetch_optional(pool)
        .await
    }
}

