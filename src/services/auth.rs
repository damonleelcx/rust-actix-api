use sqlx::PgPool;
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Utc, Duration};
use rand::RngCore;
use base64::{Engine as _, engine::general_purpose};

use crate::model::{CreateUser, UserResponse, CreateSession, CreatePasswordResetToken, UpdateUser};
use crate::repository::{UserRepository, SessionRepository, PasswordResetTokenRepository};

/// Authentication service errors
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Invalid email format")]
    InvalidEmail,
    #[error("Password must be at least 6 characters long")]
    PasswordTooShort,
    #[error("This email is already registered")]
    EmailAlreadyExists,
    #[error("Invalid email or password")]
    InvalidCredentials,
    #[error("Missing authentication token")]
    MissingToken,
    #[error("Session not found or expired")]
    SessionNotFound,
    #[error("Invalid reset token")]
    InvalidResetToken,
    #[error("This reset token has already been used")]
    ResetTokenUsed,
    #[error("This reset token has expired")]
    ResetTokenExpired,
    #[error("User not found")]
    UserNotFound,
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
    #[error("Password hash error: {0}")]
    PasswordHashError(#[from] bcrypt::BcryptError),
}

/// Authentication response
#[derive(Debug)]
pub struct AuthResult {
    pub user: UserResponse,
    pub token: String,
    pub expires_at: chrono::DateTime<Utc>,
}

/// Message result
#[derive(Debug)]
pub struct MessageResult {
    pub message: String,
}

/// Generate random token
fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    let mut bytes = vec![0u8; 32];
    rng.fill_bytes(&mut bytes);
    general_purpose::STANDARD.encode(&bytes)
}

/// Authentication service
pub struct AuthService;

impl AuthService {
    /// Register user
    pub async fn signup(
        pool: &PgPool,
        email: String,
        password: String,
    ) -> Result<AuthResult, AuthError> {
        // Validate email format
        if !email.contains('@') {
            return Err(AuthError::InvalidEmail);
        }

        // Validate password length
        if password.len() < 6 {
            return Err(AuthError::PasswordTooShort);
        }

        // Check if email already exists
        let email_exists = UserRepository::email_exists(pool, &email).await?;
        if email_exists {
            return Err(AuthError::EmailAlreadyExists);
        }

        // Hash password
        let password_hash = hash(&password, DEFAULT_COST)?;

        // Create user
        let create_user = CreateUser {
            email: email.clone(),
            password: password.clone(),
        };

        let user = UserRepository::create(pool, create_user, password_hash).await?;

        // Create session
        let token = generate_token();
        let expires_at = Utc::now() + Duration::days(30);

        let create_session = CreateSession {
            user_id: user.id,
            token: token.clone(),
            expires_at,
        };

        let _session = SessionRepository::create(pool, create_session).await?;

        Ok(AuthResult {
            user: UserResponse::from(user),
            token,
            expires_at,
        })
    }

    /// Login
    pub async fn login(
        pool: &PgPool,
        email: String,
        password: String,
    ) -> Result<AuthResult, AuthError> {
        // Find user
        let user = UserRepository::find_by_email(pool, &email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // Verify password
        let is_valid = verify(&password, &user.password_hash)?;
        if !is_valid {
            return Err(AuthError::InvalidCredentials);
        }

        // Create session
        let token = generate_token();
        let expires_at = Utc::now() + Duration::days(30);

        let create_session = CreateSession {
            user_id: user.id,
            token: token.clone(),
            expires_at,
        };

        let _session = SessionRepository::create(pool, create_session).await?;

        Ok(AuthResult {
            user: UserResponse::from(user),
            token,
            expires_at,
        })
    }

    /// Logout
    pub async fn logout(pool: &PgPool, token: String) -> Result<MessageResult, AuthError> {
        // Delete session
        let deleted = SessionRepository::delete_by_token(pool, &token).await?;

        if !deleted {
            return Err(AuthError::SessionNotFound);
        }

        Ok(MessageResult {
            message: "Successfully logged out".to_string(),
        })
    }

    /// Forgot password
    pub async fn forgot_password(
        pool: &PgPool,
        email: String,
    ) -> Result<MessageResult, AuthError> {
        // Find user
        let user = match UserRepository::find_by_email(pool, &email).await? {
            Some(user) => user,
            None => {
                // For security, return success message even if user doesn't exist
                return Ok(MessageResult {
                    message: "If the email exists, we have sent a password reset link".to_string(),
                });
            }
        };

        // Generate reset token
        let reset_token = generate_token();
        let expires_at = Utc::now() + Duration::hours(1); // Expires in 1 hour

        let create_token = CreatePasswordResetToken {
            user_id: user.id,
            token: reset_token.clone(),
            expires_at,
        };

        let _token = PasswordResetTokenRepository::create(pool, create_token).await?;

        // In a real application, an email should be sent here
        // For demonstration, we return the token (this should not be done in production)
        Ok(MessageResult {
            message: format!("Password reset token generated (for demonstration only): {}", reset_token),
        })
    }

    /// Reset password
    pub async fn reset_password(
        pool: &PgPool,
        token: String,
        new_password: String,
    ) -> Result<MessageResult, AuthError> {
        // Validate password length
        if new_password.len() < 6 {
            return Err(AuthError::PasswordTooShort);
        }

        // Find reset token
        let reset_token = PasswordResetTokenRepository::find_by_token(pool, &token)
            .await?
            .ok_or(AuthError::InvalidResetToken)?;

        // Check if token has been used
        if reset_token.used {
            return Err(AuthError::ResetTokenUsed);
        }

        // Check if token has expired
        if reset_token.expires_at < Utc::now() {
            return Err(AuthError::ResetTokenExpired);
        }

        // Hash new password
        let password_hash = hash(&new_password, DEFAULT_COST)?;

        // Update user password
        let update_user = UpdateUser {
            email: None,
            password: Some(new_password.clone()),
        };

        let _user = UserRepository::update(pool, reset_token.user_id, update_user, Some(password_hash))
            .await?
            .ok_or(AuthError::UserNotFound)?;

        // Mark token as used
        let _ = PasswordResetTokenRepository::mark_as_used(pool, reset_token.id).await?;

        // Delete all user sessions (force re-login)
        let _ = SessionRepository::delete_by_user_id(pool, reset_token.user_id).await?;

        Ok(MessageResult {
            message: "Password has been successfully reset".to_string(),
        })
    }
}

