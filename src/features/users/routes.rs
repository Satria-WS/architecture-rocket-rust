use crate::common::Result;
use crate::common::api_response::ApiResponse;
use crate::features::users::handler;
use crate::features::users::model::UserModel;
use crate::middleware::auth::AppState;
use rocket::State;
use rocket::get;
use rocket::serde::json::Json;

#[get("/user/<id>")]
async fn get_user(state: &State<AppState>, id: String) -> Result<Json<ApiResponse<UserModel>>> {
    handler::get_user(state, &id).await
}

pub fn user_routes() -> std::vec::Vec<rocket::Route> {
    routes![get_user]
}
