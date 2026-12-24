use mongodb::bson::doc;
use sea_orm::EntityTrait;

use crate::error::AppError;
use crate::models::example_model::{Entity, Model};
use crate::shared::database::AppDatabase;

/// Keep database-specific queries here rather than in the service.
pub async fn find_by_id(db: &AppDatabase, id: i64) -> Result<Option<Model>, AppError> {
    match db {
        AppDatabase::Sql(db) => Ok(Entity::find_by_id(id).one(db).await?),
        AppDatabase::Mongo(db) => Ok(db
            .collection::<Model>("examples")
            .find_one(doc! { "_id": id })
            .await?),
    }
}
