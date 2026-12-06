//! Rocket REST API library for the architecture project

#[macro_use]
extern crate rocket;

pub mod common;
pub mod config;
pub mod middleware;

pub mod features;

use middleware::auth::AppState;
use rocket::{Build, Rocket};

pub fn build_rocket(figment: rocket::figment::Figment, state: AppState) -> Rocket<Build> {
    rocket::custom(figment)
        .manage(state)
        .mount("/", common::health::routes())
        .mount("/api/v1/auth", features::auth::routes::auth_routes())
        .mount("/users", features::users::routes::user_routes())
        .register("/", common::catchers::catchers())
}
