use mongodb::bson::doc;
use sea_orm::DatabaseConnection;

use crate::error::AppError;

/// The selected primary database. SQL uses SeaORM; MongoDB uses its own driver.
#[derive(Clone)]
pub enum AppDatabase {
    Sql(DatabaseConnection),
    Mongo(mongodb::Database),
}

impl AppDatabase {
    pub async fn ping(&self) -> Result<(), AppError> {
        match self {
            Self::Sql(db) => db.ping().await?,
            Self::Mongo(db) => {
                db.run_command(doc! { "ping": 1 }).await?;
            }
        }
        Ok(())
    }
}
