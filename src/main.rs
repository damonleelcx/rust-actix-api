use actix_web::{web, App, HttpServer, Responder, Result};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

mod model;
mod repository;
mod services;
mod api;

#[derive(Serialize, Deserialize)]
struct Message {
    message: String,
}

async fn hello() -> impl Responder {
    "Hello, World!"
}

async fn health(pool: web::Data<PgPool>) -> Result<impl Responder> {
    // Test database connection
    sqlx::query("SELECT 1")
        .execute(pool.get_ref())
        .await
        .map_err(|e| actix_web::error::ErrorInternalServerError(e.to_string()))?;

    Ok(web::Json(Message {
        message: "Server is healthy and database is connected".to_string(),
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Get database URL from environment variable, or use default if not set
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:password@localhost:5432/rust_actix_api".to_string());

    println!("Connecting to database...");
    
    // Create database connection pool
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL database");

    println!("Database connected successfully!");
    println!("Starting server at http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/", web::get().to(hello))
            .route("/health", web::get().to(health))
            .service(
                web::scope("/api/auth")
                    .route("/signup", web::post().to(api::auth::signup))
                    .route("/login", web::post().to(api::auth::login))
                    .route("/logout", web::post().to(api::auth::logout))
                    .route("/forgot-password", web::post().to(api::auth::forgot_password))
                    .route("/reset-password", web::post().to(api::auth::reset_password))
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
