use crate::common::api_response::ApiResponse;
use rocket::http::Status;
use rocket::serde::json::Json;

#[rocket::get("/api/v1/health")]
fn health() -> (Status, Json<ApiResponse<&'static str>>) {
    (
        Status::Ok,
        Json(ApiResponse::success("Service is healthy", "ok")),
    )
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![health]
}
