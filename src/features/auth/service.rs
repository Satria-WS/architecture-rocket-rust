use crate::common::{AppError, Result};
use crate::features::auth::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::features::auth::model::{AuthRecord, TokenClaims, UserModel};
use crate::features::auth::repository::AuthRepository;
use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use jsonwebtoken::{EncodingKey, Header, encode};
use rand_core::OsRng;
use sqlx::SqlitePool;
use std::time::{SystemTime, UNIX_EPOCH};

const TOKEN_LIFETIME_SECONDS: u64 = 60 * 60;

pub async fn register(
    pool: &SqlitePool,
    jwt_secret: &str,
    request: RegisterRequest,
) -> Result<AuthResponse> {
    let email = request.email.trim().to_ascii_lowercase();
    let name = request.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("Name cannot be empty".into()));
    }
    let id = crate::common::utils::generate_uuid();
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(request.password.as_bytes(), &salt)
        .map_err(|error| AppError::Internal(format!("Password hashing failed: {error}")))?
        .to_string();

    let record = AuthRepository::create_user(pool, &id, name, &email, &password_hash)
        .await
        .map_err(|error| match &error {
            AppError::Database(database_error)
                if database_error
                    .as_database_error()
                    .is_some_and(|db_error| db_error.is_unique_violation()) =>
            {
                AppError::Conflict("An account with this email already exists".into())
            }
            _ => error,
        })?;

    create_auth_response(record, jwt_secret)
}

pub async fn login(
    pool: &SqlitePool,
    jwt_secret: &str,
    request: LoginRequest,
) -> Result<AuthResponse> {
    let email = request.email.trim().to_ascii_lowercase();
    let record = AuthRepository::find_by_email(pool, &email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

    let parsed_hash = PasswordHash::new(&record.password_hash)
        .map_err(|error| AppError::Internal(format!("Stored password hash is invalid: {error}")))?;
    Argon2::default()
        .verify_password(request.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;

    create_auth_response(record, jwt_secret)
}

pub async fn get_user(pool: &SqlitePool, user_id: &str) -> Result<UserModel> {
    let record = AuthRepository::find_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;
    Ok(record.into())
}

fn create_auth_response(record: AuthRecord, jwt_secret: &str) -> Result<AuthResponse> {
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| AppError::Internal(format!("System clock error: {error}")))?
        .as_secs()
        .saturating_add(TOKEN_LIFETIME_SECONDS);
    let exp = usize::try_from(expiration).map_err(|error| {
        AppError::Internal(format!("Token expiration is out of range: {error}"))
    })?;
    let claims = TokenClaims {
        sub: record.id.clone(),
        exp,
    };
    let access_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|error| AppError::Jwt(error.to_string()))?;

    Ok(AuthResponse {
        access_token,
        token_type: "Bearer",
        user: record.into(),
    })
}
