use crate::error::AppError;
use crate::models::example_model::Model;
use crate::repositories::example_repository;
use crate::shared::database::AppDatabase;

/// Apply application rules without putting database queries in a controller.
pub async fn find_by_id(db: &AppDatabase, id: i64) -> Result<Model, AppError> {
    example_repository::find_by_id(db, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Example {id} not found")))
}

#[cfg(test)]
mod tests {
    use sea_orm::{ConnectionTrait, Database};

    use super::find_by_id;
    use crate::error::AppError;
    use crate::shared::database::AppDatabase;

    #[actix_web::test]
    async fn service_loads_a_model_and_reports_a_missing_record() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        for sql in [
            "CREATE TABLE examples (id INTEGER PRIMARY KEY, name TEXT NOT NULL, internal_code TEXT)",
            "INSERT INTO examples (id, name, internal_code) VALUES (1, 'Example', 'private')",
        ] {
            db.execute_unprepared(sql).await.unwrap();
        }

        let db = AppDatabase::Sql(db);
        let model = find_by_id(&db, 1).await.unwrap();
        assert_eq!(model.name, "Example");
        assert_eq!(model.internal_code.as_deref(), Some("private"));
        assert!(matches!(
            find_by_id(&db, 2).await,
            Err(AppError::NotFound(_))
        ));
    }
}
