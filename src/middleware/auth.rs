use crate::common::AppError;
use crate::features::auth::model::TokenClaims;
use jsonwebtoken::{DecodingKey, Validation, decode};
use rocket::http::Status;
use rocket::request::{FromRequest, Outcome, Request};
use serde::Serialize;
use sqlx::SqlitePool;

pub struct AppState {
    pub pool: SqlitePool,
    pub jwt_secret: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthUser {
    pub id: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthUser {
    type Error = AppError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let Some(token) = request
            .headers()
            .get_one("Authorization")
            .and_then(|value| value.strip_prefix("Bearer "))
        else {
            return Outcome::Error((
                Status::Unauthorized,
                AppError::Unauthorized("Bearer token required".into()),
            ));
        };

        let Some(state) = request.rocket().state::<AppState>() else {
            return Outcome::Error((
                Status::InternalServerError,
                AppError::Internal("Application state is not configured".into()),
            ));
        };

        match verify_token(token, &state.jwt_secret) {
            Ok(id) => Outcome::Success(Self { id }),
            Err(error) => Outcome::Error((error.status(), error)),
        }
    }
}

pub fn verify_token(token: &str, secret: &str) -> Result<String, AppError> {
    let claims = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|error| AppError::Jwt(error.to_string()))?
    .claims;
    Ok(claims.sub)
}
