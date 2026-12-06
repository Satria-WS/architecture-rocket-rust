use crate::common::Result;
use crate::common::api_response::ApiResponse;
use crate::features::users::model::UserModel;
use crate::features::users::service::UserService;
use crate::middleware::auth::AppState;
use rocket::State;
use rocket::serde::json::Json;

pub async fn get_user(state: &State<AppState>, id: &str) -> Result<Json<ApiResponse<UserModel>>> {
    let user = UserService::get_user_by_id(&state.pool, id).await?;
    Ok(Json(ApiResponse::success("User found", user)))
}
