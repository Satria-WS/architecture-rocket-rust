use crate::common::api_response::ApiResponse;
use crate::common::{AppError, Result};
use crate::features::auth::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::features::auth::model::UserModel;
use crate::features::auth::service;
use crate::middleware::auth::{AppState, AuthUser};
use rocket::State;
use rocket::http::Status;
use rocket::serde::json::Json;
use validator::Validate;

pub async fn register(
    state: &State<AppState>,
    request: Json<RegisterRequest>,
) -> Result<(Status, Json<ApiResponse<AuthResponse>>)> {
    let request = request.into_inner();
    request
        .validate()
        .map_err(|error| AppError::Validation(error.to_string()))?;
    let response = service::register(&state.pool, &state.jwt_secret, request).await?;
    Ok((
        Status::Created,
        Json(ApiResponse::success("Account created", response)),
    ))
}

pub async fn login(
    state: &State<AppState>,
    request: Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>> {
    let request = request.into_inner();
    request
        .validate()
        .map_err(|error| AppError::Validation(error.to_string()))?;
    let response = service::login(&state.pool, &state.jwt_secret, request).await?;
    Ok(Json(ApiResponse::success("Login successful", response)))
}

pub async fn me(state: &State<AppState>, user: AuthUser) -> Result<Json<ApiResponse<UserModel>>> {
    let user = service::get_user(&state.pool, &user.id).await?;
    Ok(Json(ApiResponse::success("Current user", user)))
}
