# Rust Actix API

A RESTful API project built with Rust and Actix Web, providing user authentication functionality.

## Features

- User registration
- User login
- User logout
- Forgot password
- Reset password
- Session management

## Prerequisites

- [Rust](https://www.rust-lang.org/) (latest stable version)
- [PostgreSQL](https://www.postgresql.org/) (version 12 or higher)
- [Cargo](https://doc.rust-lang.org/cargo/) (usually installed with Rust)

## Installation Steps

### 1. Clone the project

```bash
git clone <repository-url>
cd rust-actix-api
```

### 2. Install sqlx-cli (for database migrations)

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

Or use the dev-dependencies in the project:

```bash
cargo install --path . --bin sqlx
```

### 3. Set up the database

#### Create PostgreSQL database

```bash
# Connect to PostgreSQL using psql
psql -U postgres

# Create database
CREATE DATABASE rust_actix_api;

# Exit psql
\q
```

#### Configure database connection

Create `.env` file (optional, if not created, default configuration will be used):

```bash
# Windows (PowerShell)
New-Item -Path .env -ItemType File

# Windows (CMD)
type nul > .env

# Linux/Mac
touch .env
```

Add the database connection string to the `.env` file:

```env
DATABASE_URL=postgresql://postgres:password@localhost:5432/rust_actix_api
```

**Note**: If you don't create a `.env` file, the project will use the default connection string:
```
postgresql://postgres:password@localhost:5432/rust_actix_api
```

Please modify the username, password, and database name according to your actual database configuration.

### 4. Run database migrations

```bash
sqlx migrate run
```

This will create all required database tables (users, sessions, password_reset_tokens).

### 5. Run the project

#### Development mode (with hot reload)

```bash
cargo run
```

#### Release mode (optimized build)

```bash
cargo build --release
./target/release/rust-actix-api
```

The server will start at `http://127.0.0.1:8080`.

## API Endpoints

### Health Check

- **GET** `/health` - Check server and database connection status
- **GET** `/` - Simple Hello World response

### Authentication Endpoints

All authentication endpoints are under the `/api/auth` path:

#### Signup

```bash
POST /api/auth/signup
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response** (201 Created):
```json
{
  "user": {
    "id": "uuid",
    "email": "user@example.com",
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
  },
  "token": "session_token",
  "expires_at": "2024-02-01T00:00:00Z"
}
```

#### Login

```bash
POST /api/auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response** (200 OK):
```json
{
  "user": {
    "id": "uuid",
    "email": "user@example.com",
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
  },
  "token": "session_token",
  "expires_at": "2024-02-01T00:00:00Z"
}
```

#### Logout

```bash
POST /api/auth/logout
Authorization: Bearer <token>
```

**Response** (200 OK):
```json
{
  "message": "Successfully logged out"
}
```

#### Forgot Password

```bash
POST /api/auth/forgot-password
Content-Type: application/json

{
  "email": "user@example.com"
}
```

**Response** (200 OK):
```json
{
  "message": "If the email exists, we have sent a password reset link"
}
```

**Note**: The current implementation is for demonstration purposes only and will return the reset token. In production, this should be sent via email.

#### Reset Password

```bash
POST /api/auth/reset-password
Content-Type: application/json

{
  "token": "reset_token",
  "new_password": "newpassword123"
}
```

**Response** (200 OK):
```json
{
  "message": "Password has been successfully reset"
}
```

## Usage Examples

### Using curl

```bash
# Signup
curl -X POST http://127.0.0.1:8080/api/auth/signup \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'

# Login
curl -X POST http://127.0.0.1:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'

# Logout (replace <token> with actual token)
curl -X POST http://127.0.0.1:8080/api/auth/logout \
  -H "Authorization: Bearer <token>"
```

### Using PowerShell (Windows)

```powershell
# Signup
Invoke-RestMethod -Uri "http://127.0.0.1:8080/api/auth/signup" `
  -Method Post `
  -ContentType "application/json" `
  -Body '{"email":"test@example.com","password":"password123"}'

# Login
$response = Invoke-RestMethod -Uri "http://127.0.0.1:8080/api/auth/login" `
  -Method Post `
  -ContentType "application/json" `
  -Body '{"email":"test@example.com","password":"password123"}'

$token = $response.token
Write-Host "Token: $token"

# Logout
Invoke-RestMethod -Uri "http://127.0.0.1:8080/api/auth/logout" `
  -Method Post `
  -Headers @{"Authorization"="Bearer $token"}
```

## Project Structure

```
rust-actix-api/
├── src/
│   ├── api/           # API route layer (handles HTTP requests/responses)
│   │   ├── auth.rs
│   │   └── mod.rs
│   ├── model/         # Data models
│   │   ├── user.rs
│   │   ├── session.rs
│   │   ├── password_reset.rs
│   │   └── mod.rs
│   ├── repository/    # Data access layer
│   │   ├── user.rs
│   │   ├── session.rs
│   │   ├── password_reset.rs
│   │   └── mod.rs
│   ├── services/      # Business logic layer
│   │   ├── auth.rs
│   │   └── mod.rs
│   └── main.rs        # Application entry point
├── migrations/        # Database migration files
│   ├── 20240101000000_initial_schema.sql
│   └── 20240101000001_add_password_reset_tokens.sql
├── Cargo.toml         # Project dependencies configuration
└── README.md          # Project documentation
```

## Development

### Run tests

```bash
cargo test
```

### Check code

```bash
cargo check
```

### Format code

```bash
cargo fmt
```

### Lint code

```bash
cargo clippy
```

## Database Migrations

### View migration status

```bash
sqlx migrate info
```

### Rollback last migration

```bash
sqlx migrate revert
```

### Create new migration

```bash
sqlx migrate add <migration_name>
```

Example:
```bash
sqlx migrate add add_user_avatar_column
```

## Troubleshooting

### Database connection failure

1. Ensure PostgreSQL service is running
2. Check if `DATABASE_URL` in `.env` file is correct
3. Confirm the database has been created
4. Verify username and password are correct

### Migration failure

1. Ensure `sqlx-cli` is installed
2. Check database connection configuration
3. Check if migration files have syntax errors

### Compilation errors

1. Ensure Rust version is the latest stable: `rustup update stable`
2. Clean and rebuild: `cargo clean && cargo build`

## License

[Add license information here]

