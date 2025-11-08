use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::model::password_reset::{PasswordResetToken, CreatePasswordResetToken};

/// Password reset token Repository
pub struct PasswordResetTokenRepository;

impl PasswordResetTokenRepository {
    /// Find password reset token by ID
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<PasswordResetToken>, sqlx::Error> {
        sqlx::query_as::<_, PasswordResetToken>(
            "SELECT id, user_id, token, expires_at, used, created_at FROM password_reset_tokens WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    /// Find password reset token by token
    pub async fn find_by_token(pool: &PgPool, token: &str) -> Result<Option<PasswordResetToken>, sqlx::Error> {
        sqlx::query_as::<_, PasswordResetToken>(
            "SELECT id, user_id, token, expires_at, used, created_at FROM password_reset_tokens WHERE token = $1"
        )
        .bind(token)
        .fetch_optional(pool)
        .await
    }

    /// Find valid password reset token by user ID
    pub async fn find_valid_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<Option<PasswordResetToken>, sqlx::Error> {
        let now = Utc::now();
        sqlx::query_as::<_, PasswordResetToken>(
            "SELECT id, user_id, token, expires_at, used, created_at FROM password_reset_tokens WHERE user_id = $1 AND used = false AND expires_at > $2 ORDER BY created_at DESC LIMIT 1"
        )
        .bind(user_id)
        .bind(now)
        .fetch_optional(pool)
        .await
    }

    /// Create new password reset token
    pub async fn create(pool: &PgPool, create_token: CreatePasswordResetToken) -> Result<PasswordResetToken, sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query_as::<_, PasswordResetToken>(
            r#"
            INSERT INTO password_reset_tokens (id, user_id, token, expires_at, used, created_at)
            VALUES ($1, $2, $3, $4, false, $5)
            RETURNING id, user_id, token, expires_at, used, created_at
            "#
        )
        .bind(id)
        .bind(create_token.user_id)
        .bind(&create_token.token)
        .bind(create_token.expires_at)
        .bind(now)
        .fetch_one(pool)
        .await
    }

    /// Mark token as used
    pub async fn mark_as_used(pool: &PgPool, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("UPDATE password_reset_tokens SET used = true WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Mark token as used by token string
    pub async fn mark_as_used_by_token(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("UPDATE password_reset_tokens SET used = true WHERE token = $1")
            .bind(token)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Delete expired tokens
    pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
        let now = Utc::now();
        let result = sqlx::query("DELETE FROM password_reset_tokens WHERE expires_at < $1")
            .bind(now)
            .execute(pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// Delete all tokens for a user
    pub async fn delete_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<u64, sqlx::Error> {
        let result = sqlx::query("DELETE FROM password_reset_tokens WHERE user_id = $1")
            .bind(user_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected())
    }
}

