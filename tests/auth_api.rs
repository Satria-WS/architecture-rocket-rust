use architecture_rocket_rust::build_rocket;
use architecture_rocket_rust::middleware::auth::AppState;
use rocket::http::{ContentType, Header, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::sqlite::SqlitePoolOptions;

async fn test_client() -> Client {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory database should connect");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("database migrations should run");

    let rocket = build_rocket(
        rocket::Config::figment(),
        AppState {
            pool,
            jwt_secret: "test-secret-with-at-least-thirty-two-bytes".into(),
        },
    );
    Client::tracked(rocket)
        .await
        .expect("Rocket test client should build")
}

#[rocket::async_test]
async fn register_login_and_protected_profile_work() {
    let client = test_client().await;
    let registration = json!({
        "name": "Ada Lovelace",
        "email": "Ada@example.com",
        "password": "correct horse battery staple"
    });

    let response = client
        .post("/api/v1/auth/register")
        .json(&registration)
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Created);
    let body: Value = response.into_json().await.expect("registration JSON");
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["user"]["email"], "ada@example.com");
    assert!(body["data"]["user"].get("password_hash").is_none());
    let user_id = body["data"]["user"]["id"]
        .as_str()
        .expect("registration returns a user ID");
    let token = body["data"]["access_token"]
        .as_str()
        .expect("registration returns a token");

    let user_lookup = client
        .get(format!("/users/user/{user_id}"))
        .dispatch()
        .await;
    assert_eq!(user_lookup.status(), Status::Ok);
    let user_body: Value = user_lookup.into_json().await.expect("user lookup JSON");
    assert_eq!(user_body["data"]["name"], "Ada Lovelace");
    assert!(user_body["data"].get("password_hash").is_none());

    let profile = client
        .get("/api/v1/auth/me")
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch()
        .await;
    assert_eq!(profile.status(), Status::Ok);

    let login = client
        .post("/api/v1/auth/login")
        .json(&json!({
            "email": "ADA@example.com",
            "password": "correct horse battery staple"
        }))
        .dispatch()
        .await;
    assert_eq!(login.status(), Status::Ok);

    let duplicate = client
        .post("/api/v1/auth/register")
        .json(&registration)
        .dispatch()
        .await;
    assert_eq!(duplicate.status(), Status::Conflict);
}

#[rocket::async_test]
async fn validation_and_auth_errors_use_json_responses() {
    let client = test_client().await;

    let health = client.get("/api/v1/health").dispatch().await;
    assert_eq!(health.status(), Status::Ok);

    let missing_route = client.get("/api/v1/missing").dispatch().await;
    assert_eq!(missing_route.status(), Status::NotFound);
    let missing_body: Value = missing_route.into_json().await.expect("404 JSON");
    assert_eq!(missing_body["success"], false);

    let invalid_user_id = client.get("/users/user/not-a-uuid").dispatch().await;
    assert_eq!(invalid_user_id.status(), Status::BadRequest);

    let absent_user = client
        .get("/users/user/00000000-0000-0000-0000-000000000000")
        .dispatch()
        .await;
    assert_eq!(absent_user.status(), Status::NotFound);

    let malformed_json = client
        .post("/api/v1/auth/register")
        .header(ContentType::JSON)
        .body("{")
        .dispatch()
        .await;
    assert_eq!(malformed_json.status(), Status::BadRequest);
    let malformed_body: Value = malformed_json
        .into_json()
        .await
        .expect("malformed request JSON");
    assert_eq!(malformed_body["success"], false);

    let invalid_registration = client
        .post("/api/v1/auth/register")
        .json(&json!({
            "name": "",
            "email": "not-an-email",
            "password": "short"
        }))
        .dispatch()
        .await;
    assert_eq!(invalid_registration.status(), Status::UnprocessableEntity);

    let whitespace_name = client
        .post("/api/v1/auth/register")
        .json(&json!({
            "name": " ",
            "email": "valid@example.com",
            "password": "correct horse battery staple"
        }))
        .dispatch()
        .await;
    assert_eq!(whitespace_name.status(), Status::UnprocessableEntity);

    let profile = client.get("/api/v1/auth/me").dispatch().await;
    assert_eq!(profile.status(), Status::Unauthorized);
    let body: Value = profile.into_json().await.expect("error JSON");
    assert_eq!(body["success"], false);
}
