# Copilot instructions

## Current implementation

This is a Rocket 0.5 REST API using SQLx with SQLite.

- `src/main.rs` loads configuration, initializes tracing, opens the SQLite pool (and runs embedded migrations), applies Rocket's address/port settings, and launches the app.
- `/api/v1/health` is a health endpoint.
- `/api/v1/auth/register`, `/api/v1/auth/login`, and `/api/v1/auth/me` are implemented with SQLite persistence, Argon2 password hashing, and JWT bearer authentication.
- `/users/user/<id>` is a public, read-only SQLite lookup returning the user's ID and name; invalid UUIDs return 400 and missing users return 404.
- The generic domain features from `architecture-rocket-rust.txt` are roadmap examples, not implemented behavior.

## Build and validation

- Build: `cargo build`
- Run the API: `cargo run`
- Format code: `cargo fmt -- <rustfmt-options>` or apply formatting with `cargo fmt`
- Check formatting: `cargo fmt -- --check`
- Run all tests: `cargo test`
- Run one test by name: `cargo test <test_name>`
- Run integration tests: `cargo test --test auth_api`
- Lint: `cargo clippy --all-targets --all-features`

Tests use Rocket's asynchronous local client and an in-memory SQLite database. The test target can run without a configured external database.

Specific integration test names are `register_login_and_protected_profile_work` and `validation_and_auth_errors_use_json_responses`; use `cargo test <test_name>` to run only one.

## Runtime and configuration

Copy `.env.example` to `.env`. Runtime configuration requires:

- `DATABASE_URL` (SQLite URL; the example creates a local database file)
- `JWT_SECRET` (at least 32 bytes)
- `ROCKET_PORT`
- `ROCKET_ADDRESS`
- `RUST_LOG`

`src/config/env.rs` validates these values. `src/config/db.rs` opens the SQLite pool and applies `migrations/` through SQLx's embedded migrator. Keep `.env` local; update `.env.example` when configuration variables change.

## Architecture

The binary entry point calls `build_rocket` in `src/lib.rs`; it attaches `AppState` (SQLite pool and JWT secret), mounts auth and users route collections, and registers JSON error catchers.

The intended feature flow is:

`main -> routes/handlers -> service -> repository -> SQLx/SQLite`

- `src/features/<feature>/routes.rs` owns Rocket route macros and exports `*_routes()`.
- `handler.rs` contains HTTP-facing request validation and delegates business operations to services.
- `service.rs` contains business logic and should not depend on Rocket request types.
- `repository.rs` owns parameterized SQLx queries; keep HTTP behavior and business rules out of it.
- Cross-feature operations should call the destination feature's service, not its repository.
- `src/middleware/auth.rs` defines shared `AppState`, the `AuthUser` bearer-token request guard, and token verification.
- `src/common/` holds `AppError`, the shared `Result<T>` alias, JSON response envelopes, catchers, and utilities.
- `src/config/` owns environment parsing and SQLite connection/migration setup.

The main HTTP surfaces are mounted by `src/lib.rs`:

- `GET /api/v1/health` is mounted from `common::health`.
- `/api/v1/auth/register`, `/api/v1/auth/login`, and `/api/v1/auth/me` are mounted under `/api/v1/auth`.
- `GET /users/user/<id>` is mounted under `/users`.

At startup, `src/main.rs` calls `Config::from_env()`, creates the SQLx SQLite pool (which enables foreign keys and runs embedded migrations), builds Rocket state, and launches the server.

## Code conventions

- The crate uses Rust edition 2024. Follow snake_case for files/functions and PascalCase for types.
- Feature modules follow the existing `dto.rs`, `model.rs`, `repository.rs`, `service.rs`, `handler.rs`, and `routes.rs` layout where needed.
- Route collections return `Vec<rocket::Route>` and are mounted in `build_rocket`.
- Use `crate::common::Result<T>` for operations returning `AppError`; preserve its variants and the common JSON error response behavior.
- Keep SQL parameterized using SQLite bind placeholders (`?`/`?1`); never interpolate input into SQL.
- Keep password hashes out of response DTOs/models. Public user responses use a safe `UserModel`, separate from `AuthRecord`.
- Use Serde derives for JSON DTOs. Incoming auth DTOs use the existing `validator` crate; validate them in route handlers.
- Add SQLite migrations under `migrations/`; they are embedded and run at startup.
- Auth access tokens use a one-hour expiry; keep password hashes out of public user models.
- The architecture document is a roadmap; distinguish implemented code from future examples, and keep it consistent with SQLite rather than PostgreSQL.
- Integration tests create their own one-connection in-memory pool and run `migrations/`; do not assume a local `.env` or database file is needed for tests.
