//! `MEILISEARCH_*` settings: optional full-text search.

use std::io;

use super::{invalid, setting};

#[derive(Clone)]
pub struct SearchConfig {
    pub url: String,
    pub master_key: String,
    pub index: String,
}

/// Returns `None` when search is not configured. `MEILISEARCH_URL` and
/// `MEILISEARCH_MASTER_KEY` must be set together; `MEILISEARCH_INDEX` defaults
/// to `documents`.
pub(crate) fn from_env() -> io::Result<Option<SearchConfig>> {
    let url = setting("MEILISEARCH_URL")?;
    let key = setting("MEILISEARCH_MASTER_KEY")?;
    let index = setting("MEILISEARCH_INDEX")?;
    match (url, key) {
        (None, None) => {
            if index.is_some() {
                return Err(invalid(
                    "MEILISEARCH_INDEX requires MEILISEARCH_URL and MEILISEARCH_MASTER_KEY",
                ));
            }
            Ok(None)
        }
        (Some(url), Some(key)) => {
            let url = validate_url(&url)?;
            if key.trim().is_empty() {
                return Err(invalid("MEILISEARCH_MASTER_KEY must not be blank"));
            }
            let index = index.unwrap_or_else(|| "documents".to_owned());
            if !valid_index(&index) {
                return Err(invalid(
                    "MEILISEARCH_INDEX must use 1-64 ASCII letters, digits, hyphens, or underscores",
                ));
            }
            Ok(Some(SearchConfig {
                url,
                master_key: key,
                index,
            }))
        }
        _ => Err(invalid(
            "MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together",
        )),
    }
}

fn validate_url(value: &str) -> io::Result<String> {
    let rest = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"));
    let valid = rest.is_some_and(|rest| {
        let authority = rest.split('/').next().unwrap_or("");
        !authority.is_empty()
            && !authority.contains('@')
            && !rest.contains('?')
            && !rest.contains('#')
            && !rest.chars().any(char::is_whitespace)
    });
    if !valid {
        return Err(invalid(
            "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment",
        ));
    }
    Ok(value.trim_end_matches('/').to_owned())
}

fn valid_index(index: &str) -> bool {
    !index.is_empty()
        && index.len() <= 64
        && index
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_and_indexes_are_validated() {
        assert_eq!(
            validate_url("http://meilisearch:7700/").unwrap(),
            "http://meilisearch:7700"
        );
        assert!(validate_url("ftp://meilisearch:7700").is_err());
        assert!(validate_url("http://user:pass@meilisearch:7700").is_err());
        assert!(validate_url("http://meilisearch:7700?x=1").is_err());
        assert!(valid_index("documents"));
        assert!(valid_index("my-index_1"));
        assert!(!valid_index("bad index"));
    }
}
