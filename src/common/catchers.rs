use crate::common::api_response::ApiResponse;
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{Catcher, catch};

#[catch(400)]
fn bad_request() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (Status::BadRequest, Json(ApiResponse::error("Bad request")))
}

#[catch(401)]
fn unauthorized() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (
        Status::Unauthorized,
        Json(ApiResponse::error("Unauthorized")),
    )
}

#[catch(403)]
fn forbidden() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (Status::Forbidden, Json(ApiResponse::error("Forbidden")))
}

#[catch(404)]
fn not_found() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (Status::NotFound, Json(ApiResponse::error("Not found")))
}

#[catch(409)]
fn conflict() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (Status::Conflict, Json(ApiResponse::error("Conflict")))
}

#[catch(422)]
fn unprocessable_entity() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (
        Status::UnprocessableEntity,
        Json(ApiResponse::error("Unprocessable entity")),
    )
}

#[catch(500)]
fn internal_server_error() -> (Status, Json<ApiResponse<serde_json::Value>>) {
    (
        Status::InternalServerError,
        Json(ApiResponse::error("Internal server error")),
    )
}

pub fn catchers() -> Vec<Catcher> {
    catchers![
        bad_request,
        unauthorized,
        forbidden,
        not_found,
        conflict,
        unprocessable_entity,
        internal_server_error
    ]
}
