use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub rocket_port: u16,
    pub rocket_address: String,
    pub rust_log: String,
}

/// Error types for environment configuration
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Missing DATABASE_URL")]
    MissingDatabaseUrl,

    #[error(
        "DATABASE_URL must use SQLite (for example sqlite://architecture-rocket-rust.db?mode=rwc)"
    )]
    InvalidDatabaseUrl,

    #[error("Missing JWT_SECRET")]
    MissingJwtSecret,

    #[error("JWT_SECRET must contain at least 32 bytes")]
    WeakJwtSecret,

    #[error("Missing ROCKET_PORT")]
    MissingRocketPort,

    #[error("Invalid ROCKET_PORT: {0}")]
    InvalidRocketPort(String),

    #[error("Missing ROCKET_ADDRESS")]
    MissingRocketAddress,

    #[error("Missing RUST_LOG")]
    MissingRustLog,

    #[error("Invalid RUST_LOG: {0}")]
    InvalidRustLog(String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();

        use std::env;

        let database_url = env::var("DATABASE_URL").map_err(|_| ConfigError::MissingDatabaseUrl)?;
        if !database_url.starts_with("sqlite:") {
            return Err(ConfigError::InvalidDatabaseUrl);
        }
        let jwt_secret = env::var("JWT_SECRET").map_err(|_| ConfigError::MissingJwtSecret)?;
        if jwt_secret.len() < 32 {
            return Err(ConfigError::WeakJwtSecret);
        }
        let rocket_port = env::var("ROCKET_PORT")
            .map_err(|_| ConfigError::MissingRocketPort)?
            .parse::<u16>()
            .map_err(|error| ConfigError::InvalidRocketPort(error.to_string()))?;
        let rocket_address =
            env::var("ROCKET_ADDRESS").map_err(|_| ConfigError::MissingRocketAddress)?;
        let rust_log = env::var("RUST_LOG").map_err(|_| ConfigError::MissingRustLog)?;
        tracing_subscriber::EnvFilter::try_new(&rust_log)
            .map_err(|error| ConfigError::InvalidRustLog(error.to_string()))?;

        Ok(Config {
            database_url,
            jwt_secret,
            rocket_port,
            rocket_address,
            rust_log,
        })
    }
}
