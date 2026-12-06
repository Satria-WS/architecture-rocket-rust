# Rocket Rust API

A beginner-friendly REST API written in Rust. It lets people create accounts, log in, and get their profile. The app stores account information in SQLite and protects profile access with a JWT login token.

## What This Project Uses

- **Rust** and **Cargo**: write and run the application.
- **Rocket**: create the web server and API routes.
- **SQLite**: store users in a small local database file.
- **SQLx**: run database queries and migrations.
- **Argon2**: securely turn passwords into password hashes.
- **JWT**: create short-lived login tokens.

## What the API Can Do

- Check whether the server is healthy.
- Register a new account.
- Log in with an email and password.
- Read the current logged-in user's profile.
- Find a public user's ID and name with a valid UUID.

Passwords are never sent back in API responses.

## Before You Start

Install:

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo, which is installed automatically with Rust

You can check the installation from PowerShell:

```powershell
rustc --version
cargo --version
```

## 1. Create the Environment File

The app needs settings from a local `.env` file.

In the project folder, copy the example file:

```powershell
Copy-Item .env.example .env
```

The example settings are:

```env
DATABASE_URL=sqlite://architecture-rocket-rust.db?mode=rwc
JWT_SECRET=your_super_secret_jwt_key_change_this_in_production
ROCKET_PORT=8080
ROCKET_ADDRESS=127.0.0.1
RUST_LOG=info
```

Important:

- `DATABASE_URL` must start with `sqlite:`.
- `JWT_SECRET` must contain at least 32 characters.
- Do not reuse the example JWT secret in a real production app.
- The `.env` file is local configuration and should not be committed.

## 2. Start the API

Run:

```powershell
cargo run
```

The first run downloads dependencies, creates the SQLite database, and applies migrations.

When it starts successfully, open:

```text
http://127.0.0.1:8080/api/v1/health
```

The database file is named `architecture-rocket-rust.db`.

## API Routes

| Method | Route | What it does |
| --- | --- | --- |
| `GET` | `/api/v1/health` | Checks whether the API is running |
| `POST` | `/api/v1/auth/register` | Creates a user account |
| `POST` | `/api/v1/auth/login` | Checks email and password, then returns a token |
| `GET` | `/api/v1/auth/me` | Returns the current user's profile; requires a token |
| `GET` | `/users/user/<id>` | Finds a user's ID and name with a valid UUID |

## Try the API

### Register an account

```powershell
$body = @{
    name = "Ada Lovelace"
    email = "ada@example.com"
    password = "correct horse battery staple"
} | ConvertTo-Json

Invoke-RestMethod `
  -Uri "http://127.0.0.1:8080/api/v1/auth/register" `
  -Method Post `
  -ContentType "application/json" `
  -Body $body
```

The response contains:

- `access_token`: the login token
- `token_type`: normally `Bearer`
- `user`: public account information

### Log in

```powershell
$body = @{
    email = "ada@example.com"
    password = "correct horse battery staple"
} | ConvertTo-Json

Invoke-RestMethod `
  -Uri "http://127.0.0.1:8080/api/v1/auth/login" `
  -Method Post `
  -ContentType "application/json" `
  -Body $body
```

Email addresses are accepted without regard to letter case.

### Read the current user's profile

Replace `YOUR_ACCESS_TOKEN` with the `access_token` from registration or login:

```powershell
$headers = @{
    Authorization = "Bearer YOUR_ACCESS_TOKEN"
}

Invoke-RestMethod `
  -Uri "http://127.0.0.1:8080/api/v1/auth/me" `
  -Headers $headers
```

A token is valid for one hour.

### Find a public user

Replace `USER_UUID` with the ID returned during registration:

```powershell
Invoke-RestMethod `
  -Uri "http://127.0.0.1:8080/users/user/USER_UUID"
```

Invalid UUID values return `400 Bad Request`. Unknown valid UUID values return `404 Not Found`.

## API Response Format

Successful responses contain a `success` flag, a message, and optional data:

```json
{
  "success": true,
  "message": "Login successful",
  "data": {}
}
```

Error responses use the same JSON style:

```json
{
  "success": false,
  "message": "Unauthorized",
  "data": null
}
```

## Development Commands

Build the project:

```powershell
cargo build
```

Format the Rust source:

```powershell
cargo fmt
```

Check formatting:

```powershell
cargo fmt -- --check
```

Run the complete test suite:

```powershell
cargo test
```

Run one test:

```powershell
cargo test register_login_and_protected_profile_work
cargo test validation_and_auth_errors_use_json_responses
```

Run the auth integration test file:

```powershell
cargo test --test auth_api
```

Run Clippy:

```powershell
cargo clippy --all-targets --all-features
```

The tests use an in-memory SQLite database, so they do not require the local `.env` file or database file.

## How the Code Is Organized

- `src/main.rs`: loads settings and starts Rocket.
- `src/lib.rs`: creates the app and connects routes to it.
- `src/config/`: reads environment settings and connects to SQLite.
- `src/features/auth/`: registration, login, JWT response, and current-user logic.
- `src/features/users/`: public user lookup.
- `src/middleware/auth.rs`: checks Bearer tokens and shared application state.
- `src/common/`: JSON responses, shared errors, catchers, and health route.
- `migrations/`: SQLite database table definitions.
- `tests/`: API integration tests.

In normal feature code, a request follows this flow:

```text
Route -> Handler -> Service -> Repository -> SQLite
```

- Routes define HTTP paths.
- Handlers read requests and validate input.
- Services handle application rules.
- Repositories run parameterized SQL queries.

For a beginner-friendly explanation of the full application flow and the recommended reading order, see [Flow Aplikasi untuk Pemula](./flow-app.md).
