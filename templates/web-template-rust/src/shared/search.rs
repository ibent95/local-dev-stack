//! Optional Meilisearch client for full-text search.
//!
//! The service is built by `bootstrap/search` from `MEILISEARCH_*` settings and
//! stays `None` when the integration is not configured. The index is created on
//! startup with `id` as primary key, so every document's `id` is a string.

use std::{fmt, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::config::search::SearchConfig;

#[derive(Debug)]
pub enum SearchError {
    Unavailable,
    Rejected,
    Invalid,
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("search service is unavailable"),
            Self::Rejected => f.write_str("search service rejected the request"),
            Self::Invalid => f.write_str("search service returned an invalid response"),
        }
    }
}

impl std::error::Error for SearchError {}

#[derive(Clone)]
pub struct SearchService {
    base: String,
    key: String,
    index: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct SearchResponse<T> {
    hits: Vec<T>,
}

impl SearchService {
    pub fn new(config: &SearchConfig) -> Result<Self, SearchError> {
        super::tls::init().map_err(|_| SearchError::Unavailable)?;
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|_| SearchError::Unavailable)?;
        Ok(Self {
            base: config.url.trim_end_matches('/').to_owned(),
            key: config.master_key.clone(),
            index: config.index.clone(),
            http,
        })
    }

    /// Index name this client reads and writes.
    pub fn index(&self) -> &str {
        &self.index
    }

    /// Create the index when missing (primary key `id`). An existing index is
    /// left untouched, so startup is idempotent.
    pub async fn ensure_index(&self) -> Result<(), SearchError> {
        let response = self
            .http
            .post(format!("{}/indexes", self.base))
            .bearer_auth(&self.key)
            .json(&serde_json::json!({ "uid": self.index, "primaryKey": "id" }))
            .send()
            .await
            .map_err(|_| SearchError::Unavailable)?;
        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            if !body.contains("index_already_exists") {
                log::error!("Meilisearch create index failed: {body}");
                return Err(SearchError::Rejected);
            }
        }
        Ok(())
    }

    /// Insert or replace a document. The document must carry an `id` field.
    pub async fn index_document<T: Serialize>(&self, document: &T) -> Result<(), SearchError> {
        let response = self
            .http
            .put(format!("{}/indexes/{}/documents", self.base, self.index))
            .bearer_auth(&self.key)
            .json(document)
            .send()
            .await
            .map_err(|_| SearchError::Unavailable)?;
        if !response.status().is_success() {
            log::error!("Meilisearch index document failed: {}", response.status());
            return Err(SearchError::Rejected);
        }
        Ok(())
    }

    /// Delete one document by its primary key.
    pub async fn delete_document(&self, id: &str) -> Result<(), SearchError> {
        let response = self
            .http
            .delete(format!(
                "{}/indexes/{}/documents/{}",
                self.base, self.index, id
            ))
            .bearer_auth(&self.key)
            .send()
            .await
            .map_err(|_| SearchError::Unavailable)?;
        if !response.status().is_success() {
            log::error!("Meilisearch delete document failed: {}", response.status());
            return Err(SearchError::Rejected);
        }
        Ok(())
    }

    /// Run a search and return the hits as `T` (match the fields you indexed).
    /// `limit` caps the number of hits.
    pub async fn search<T: DeserializeOwned>(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<T>, SearchError> {
        let response = self
            .http
            .post(format!("{}/indexes/{}/search", self.base, self.index))
            .bearer_auth(&self.key)
            .json(&serde_json::json!({ "q": query, "limit": limit }))
            .send()
            .await
            .map_err(|_| SearchError::Unavailable)?;
        if !response.status().is_success() {
            log::error!("Meilisearch search failed: {}", response.status());
            return Err(SearchError::Rejected);
        }
        let body: SearchResponse<T> = response.json().await.map_err(|_| SearchError::Invalid)?;
        Ok(body.hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    fn mock_search_service(
        replies: Vec<(u16, &'static str)>,
    ) -> (SearchService, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let recorded = seen.clone();
        thread::spawn(move || {
            for (status, body) in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 4096];
                let request = loop {
                    let read = stream.read(&mut chunk).unwrap();
                    if read == 0 {
                        break String::from_utf8_lossy(&buffer).into_owned();
                    }
                    buffer.extend_from_slice(&chunk[..read]);
                    let text = String::from_utf8_lossy(&buffer).into_owned();
                    if let Some(end) = text.find("\r\n\r\n") {
                        let length = text[..end]
                            .lines()
                            .find_map(|line| {
                                let (name, value) = line.split_once(':')?;
                                name.eq_ignore_ascii_case("content-length")
                                    .then(|| value.trim().parse::<usize>().ok())
                                    .flatten()
                            })
                            .unwrap_or(0);
                        if buffer.len() >= end + 4 + length {
                            break text;
                        }
                    }
                };
                recorded.lock().unwrap().push(request);
                let reply = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        let config = SearchConfig {
            url: format!("http://{address}"),
            master_key: "test-key".into(),
            index: "app".into(),
        };
        (SearchService::new(&config).unwrap(), seen)
    }

    #[tokio::test]
    async fn client_calls_the_meilisearch_api_with_the_index_and_key() {
        let (service, seen) = mock_search_service(vec![
            (409, r#"{"code":"index_already_exists"}"#),
            (202, r#"{"taskUid":0}"#),
            (200, r#"{"hits":[{"id":"1","title":"Hello"}]}"#),
            (202, r#"{"taskUid":1}"#),
        ]);
        service.ensure_index().await.unwrap();
        service
            .index_document(&serde_json::json!({"id": "1", "title": "Hello"}))
            .await
            .unwrap();
        let hits: Vec<serde_json::Value> = service.search("hello", 5).await.unwrap();
        assert_eq!(hits, vec![serde_json::json!({"id": "1", "title": "Hello"})]);
        service.delete_document("1").await.unwrap();

        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 4);
        for (request, expected) in seen.iter().zip([
            "POST /indexes ",
            "PUT /indexes/app/documents ",
            "POST /indexes/app/search ",
            "DELETE /indexes/app/documents/1 ",
        ]) {
            assert!(request.starts_with(expected), "unexpected request: {request}");
            assert!(
                request
                    .to_ascii_lowercase()
                    .contains("authorization: bearer test-key")
            );
        }
        assert!(seen[0].contains(r#""primaryKey":"id""#));
        assert!(seen[2].contains(r#""q":"hello""#));
    }
}
