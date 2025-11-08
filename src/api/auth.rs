use actix_web::{web, HttpResponse, Result, HttpRequest};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::services::{AuthService, AuthError};

/// Signup request
#[derive(Debug, Deserialize)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Forgot password request
#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

/// Reset password request
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

/// Authentication response
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: crate::model::UserResponse,
    pub token: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// Message response
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub message: String,
}

/// Convert service errors to HTTP responses
fn handle_auth_error(error: AuthError) -> HttpResponse {
    match error {
        AuthError::InvalidEmail | AuthError::PasswordTooShort => {
            HttpResponse::BadRequest().json(MessageResponse {
                message: error.to_string(),
            })
        }
        AuthError::EmailAlreadyExists => {
            HttpResponse::Conflict().json(MessageResponse {
                message: error.to_string(),
            })
        }
        AuthError::InvalidCredentials | AuthError::MissingToken => {
            HttpResponse::Unauthorized().json(MessageResponse {
                message: error.to_string(),
            })
        }
        AuthError::SessionNotFound | AuthError::InvalidResetToken | AuthError::UserNotFound => {
            HttpResponse::NotFound().json(MessageResponse {
                message: error.to_string(),
            })
        }
        AuthError::ResetTokenUsed | AuthError::ResetTokenExpired => {
            HttpResponse::BadRequest().json(MessageResponse {
                message: error.to_string(),
            })
        }
        AuthError::DatabaseError(e) => {
            HttpResponse::InternalServerError().json(MessageResponse {
                message: format!("Server error: {}", e),
            })
        }
        AuthError::PasswordHashError(e) => {
            HttpResponse::InternalServerError().json(MessageResponse {
                message: format!("Server error: {}", e),
            })
        }
    }
}

/// Signup endpoint
pub async fn signup(
    pool: web::Data<PgPool>,
    req: web::Json<SignupRequest>,
) -> Result<HttpResponse> {
    match AuthService::signup(pool.get_ref(), req.email.clone(), req.password.clone()).await {
        Ok(result) => Ok(HttpResponse::Created().json(AuthResponse {
            user: result.user,
            token: result.token,
            expires_at: result.expires_at,
        })),
        Err(error) => Ok(handle_auth_error(error)),
    }
}

/// Login endpoint
pub async fn login(
    pool: web::Data<PgPool>,
    req: web::Json<LoginRequest>,
) -> Result<HttpResponse> {
    match AuthService::login(pool.get_ref(), req.email.clone(), req.password.clone()).await {
        Ok(result) => Ok(HttpResponse::Ok().json(AuthResponse {
            user: result.user,
            token: result.token,
            expires_at: result.expires_at,
        })),
        Err(error) => Ok(handle_auth_error(error)),
    }
}

/// Logout endpoint
pub async fn logout(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse> {
    // Get token from request header
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| AuthError::MissingToken)
        .map_err(|e| actix_web::error::ErrorUnauthorized(e.to_string()))?;

    match AuthService::logout(pool.get_ref(), token.to_string()).await {
        Ok(result) => Ok(HttpResponse::Ok().json(MessageResponse {
            message: result.message,
        })),
        Err(error) => Ok(handle_auth_error(error)),
    }
}

/// Forgot password endpoint
pub async fn forgot_password(
    pool: web::Data<PgPool>,
    req: web::Json<ForgotPasswordRequest>,
) -> Result<HttpResponse> {
    match AuthService::forgot_password(pool.get_ref(), req.email.clone()).await {
        Ok(result) => Ok(HttpResponse::Ok().json(MessageResponse {
            message: result.message,
        })),
        Err(error) => Ok(handle_auth_error(error)),
    }
}

/// Reset password endpoint
pub async fn reset_password(
    pool: web::Data<PgPool>,
    req: web::Json<ResetPasswordRequest>,
) -> Result<HttpResponse> {
    match AuthService::reset_password(pool.get_ref(), req.token.clone(), req.new_password.clone()).await {
        Ok(result) => Ok(HttpResponse::Ok().json(MessageResponse {
            message: result.message,
        })),
        Err(error) => Ok(handle_auth_error(error)),
    }
}

