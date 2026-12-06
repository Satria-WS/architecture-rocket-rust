use crate::common::{AppError, Result};
use crate::features::users::model::UserModel;
use crate::features::users::repository::UserRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct UserService;

impl UserService {
    pub async fn get_user_by_id(pool: &SqlitePool, id: &str) -> Result<UserModel> {
        let id = Uuid::parse_str(id)
            .map_err(|_| AppError::BadRequest("User ID must be a UUID".into()))?
            .to_string();
        UserRepository::get_user_by_id(pool, &id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".into()))
    }
}
