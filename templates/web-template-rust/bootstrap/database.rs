use mongodb::{bson::doc, Client};
use sea_orm::{Database, DatabaseConnection};

use crate::config::database::{prepare_sqlite, DatabaseSettings};
use crate::config::connection_error;
use crate::shared::database::AppDatabase;

/// Connect using DB_* settings, defaulting to SQLite.
pub async fn establish_connection() -> Result<AppDatabase, Box<dyn std::error::Error>> {
    let settings = DatabaseSettings::from_env()?;
    let url = settings.url()?;
    crate::shared::tls::init()?;
    if matches!(settings.driver()?.to_ascii_lowercase().as_str(), "mongo" | "mongodb") {
        let client = Client::with_uri_str(&url)
            .await
            .map_err(|err| connection_error("MongoDB", &url, err))?;
        let db = client.database(settings.name());
        db.run_command(doc! { "ping": 1 })
            .await
            .map_err(|err| connection_error("MongoDB", &url, err))?;
        Ok(AppDatabase::Mongo(db))
    } else {
        prepare_sqlite(&url)?;
        let db: DatabaseConnection = Database::connect(&url)
            .await
            .map_err(|err| connection_error("SQL database", &url, err))?;
        Ok(AppDatabase::Sql(db))
    }
}
