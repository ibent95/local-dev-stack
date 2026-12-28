use crate::config::search;
use crate::shared::search::SearchService;

/// Build the optional Meilisearch client and ensure its index exists.
pub async fn configure() -> Result<Option<SearchService>, Box<dyn std::error::Error>> {
    let Some(config) = search::from_env()? else {
        return Ok(None);
    };
    let service = SearchService::new(&config)?;
    service.ensure_index().await.map_err(|err| {
        std::io::Error::other(format!("Meilisearch setup failed: {err}"))
    })?;
    Ok(Some(service))
}
