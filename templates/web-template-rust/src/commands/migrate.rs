//! `cargo run -- migrate` - apply `migrations/` to the configured SQL database.
//!
//! Files are embedded at compile time by `sqlx::migrate!` and applied in
//! filename order; each one runs once and is recorded in `_sqlx_migrations`.
//! MongoDB is not covered by SQL migrations and stops with a clear message.

use std::error::Error;

use sqlx::migrate::Migrator;

use crate::config::database::{DatabaseSettings, prepare_sqlite};

const MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub async fn run() -> Result<(), Box<dyn Error>> {
    let settings = DatabaseSettings::from_env()?;
    let driver = settings.driver()?.to_ascii_lowercase();
    let url = settings.url()?;
    match driver.as_str() {
        "sqlite" => {
            prepare_sqlite(&url)?;
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .connect(&url)
                .await?;
            MIGRATOR.run(&pool).await?;
        }
        "postgres" | "postgresql" => {
            let pool = sqlx::postgres::PgPoolOptions::new()
                .connect(&url)
                .await?;
            MIGRATOR.run(&pool).await?;
        }
        "mysql" | "mariadb" => {
            let pool = sqlx::mysql::MySqlPoolOptions::new()
                .connect(&url)
                .await?;
            MIGRATOR.run(&pool).await?;
        }
        "mongo" | "mongodb" => {
            return Err("SQL migrations are not supported for MongoDB".into());
        }
        other => return Err(format!("DB_DRIVER {other} is not supported by migrations").into()),
    }
    log::info!("migrations applied");
    Ok(())
}
