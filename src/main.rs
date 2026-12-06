use architecture_rocket_rust::config::db::DbConfig;
use architecture_rocket_rust::config::env::Config;
use architecture_rocket_rust::middleware::auth::AppState;
use std::error::Error;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    let filter = EnvFilter::try_new(&config.rust_log)?;
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let pool = DbConfig::connect(&config.database_url).await?;
    let figment = rocket::Config::figment()
        .merge(("address", config.rocket_address))
        .merge(("port", config.rocket_port));
    architecture_rocket_rust::build_rocket(
        figment,
        AppState {
            pool,
            jwt_secret: config.jwt_secret,
        },
    )
    .launch()
    .await?;

    Ok(())
}
