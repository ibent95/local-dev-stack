use crate::bootstrap::{search, server};
use crate::config::{app, database, rate_limit};
use crate::shared::logging;

/// Read the settings, then serve. Configuration errors stop the process with
/// the failing variable name.
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let settings = app::load()?;
    logging::init_with_default(settings.log_level.as_str())?;
    database::url()?;
    let throttle = rate_limit::load()?;
    let search = search::configure().await?;
    crate::shared::utility::utility().info(&format!(
        "Meilisearch: {}",
        if search.is_some() { "enabled" } else { "disabled" }
    ));
    server::serve(&settings, &throttle, search).await
}
