use rocket::serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, FromRow, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct UserModel {
    pub id: String,
    pub name: String,
}
