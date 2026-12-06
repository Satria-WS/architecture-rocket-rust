use crate::common::Result;
use crate::common::api_response::ApiResponse;
use crate::features::auth::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::features::auth::handler;
use crate::features::auth::model::UserModel;
use crate::middleware::auth::{AppState, AuthUser};
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{Route, State, get, post};

#[post("/register", data = "<request>")]
async fn register(
    state: &State<AppState>,
    request: Json<RegisterRequest>,
) -> Result<(Status, Json<ApiResponse<AuthResponse>>)> {
    handler::register(state, request).await
}

#[post("/login", data = "<request>")]
async fn login(
    state: &State<AppState>,
    request: Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>> {
    handler::login(state, request).await
}

#[get("/me")]
async fn me(state: &State<AppState>, user: AuthUser) -> Result<Json<ApiResponse<UserModel>>> {
    handler::me(state, user).await
}

pub fn auth_routes() -> Vec<Route> {
    routes![register, login, me]
}
