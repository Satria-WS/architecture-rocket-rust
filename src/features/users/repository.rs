use crate::common::Result;
use crate::features::users::model::UserModel;
use sqlx::SqlitePool;

pub struct UserRepository;

impl UserRepository {
    pub async fn get_user_by_id(pool: &SqlitePool, id: &str) -> Result<Option<UserModel>> {
        let user = sqlx::query_as::<_, UserModel>("SELECT id, name FROM users WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(user)
    }
}
