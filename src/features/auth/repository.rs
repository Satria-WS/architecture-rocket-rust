use crate::common::Result;
use crate::features::auth::model::AuthRecord;
use sqlx::SqlitePool;

pub struct AuthRepository;

impl AuthRepository {
    pub async fn create_user(
        pool: &SqlitePool,
        id: &str,
        name: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<AuthRecord> {
        sqlx::query("INSERT INTO users (id, name, email, password_hash) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(name)
            .bind(email)
            .bind(password_hash)
            .execute(pool)
            .await?;

        Self::find_by_id(pool, id)
            .await?
            .ok_or_else(|| crate::common::AppError::Internal("Created user was not found".into()))
    }

    pub async fn find_by_email(pool: &SqlitePool, email: &str) -> Result<Option<AuthRecord>> {
        let record = sqlx::query_as::<_, AuthRecord>(
            "SELECT id, name, email, password_hash, role, created_at, updated_at \
             FROM users WHERE email = ?",
        )
        .bind(email)
        .fetch_optional(pool)
        .await?;

        Ok(record)
    }

    pub async fn find_by_id(pool: &SqlitePool, id: &str) -> Result<Option<AuthRecord>> {
        let record = sqlx::query_as::<_, AuthRecord>(
            "SELECT id, name, email, password_hash, role, created_at, updated_at \
             FROM users WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(record)
    }
}
