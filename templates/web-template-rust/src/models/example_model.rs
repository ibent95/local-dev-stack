//! Example entity for an application-created SQL table or MongoDB collection.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "examples")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(rename = "_id")]
    pub id: i64,
    pub name: String,
    pub internal_code: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[cfg(test)]
mod tests {
    use super::Model;

    #[test]
    fn example_model_maps_its_integer_id_to_mongodb_id() {
        let model = Model {
            id: 42,
            name: "Example".into(),
            internal_code: Some("private".into()),
        };
        let document = mongodb::bson::to_document(&model).unwrap();
        assert_eq!(document.get_i64("_id").unwrap(), 42);
        assert_eq!(mongodb::bson::from_document::<Model>(document).unwrap(), model);
    }
}
