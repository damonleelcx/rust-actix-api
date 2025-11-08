# Database Migrations

This project uses [sqlx-cli](https://github.com/launchbadge/sqlx) to manage database migrations.

## Install sqlx-cli

If you haven't installed sqlx-cli yet, you can install it using the following methods:

```bash
# Install using cargo (recommended)
cargo install sqlx-cli --no-default-features --features postgres

# Or use dev-dependencies in the project
cargo install --path . --bin sqlx
```

## Configure database connection

Make sure your `.env` file contains the `DATABASE_URL` environment variable:

```env
DATABASE_URL=postgresql://username:password@localhost:5432/database_name
```

## Run migrations

### Create new migration file

```bash
sqlx migrate add <migration_name>
```

Example:
```bash
sqlx migrate add add_user_avatar_column
```

### Run all pending migrations

```bash
sqlx migrate run
```

### Rollback last migration

```bash
sqlx migrate revert
```

### View migration status

```bash
sqlx migrate info
```

## Migration file notes

- Migration files are located in the `migrations/` directory
- File naming format: `YYYYMMDDHHMMSS_description.sql`
- Migrations are executed in timestamp order
- Each migration file should contain reversible SQL statements (up and down)

## Notes

1. Always backup the database before running migrations in production
2. Once migration files are committed to version control, they should not be modified
3. If you need to modify an already executed migration, create a new migration file

