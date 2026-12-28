use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

/// An HTTP request error.
#[derive(Debug)]
pub struct HttpError(String);

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for HttpError {}

/// A small JSON-friendly HTTP client.
pub struct Http;

impl Http {
    fn client() -> Result<&'static reqwest::Client, HttpError> {
        static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
        if let Some(client) = CLIENT.get() {
            return Ok(client);
        }
        super::tls::init().map_err(|err| HttpError(format!("TLS initialization failed: {err}")))?;
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|err| HttpError(format!("HTTP client: {err}")))?;
        Ok(CLIENT.get_or_init(|| client))
    }

    /// Send a GET request and return the response body.
    pub async fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, HttpError> {
        self.send(reqwest::Method::GET, url, None, headers).await
    }

    /// Send a JSON body and return the response body.
    pub async fn post_json(
        &self,
        url: &str,
        body: &Value,
        headers: &[(&str, &str)],
    ) -> Result<String, HttpError> {
        self.send(reqwest::Method::POST, url, Some(body), headers).await
    }

    async fn send(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<&Value>,
        headers: &[(&str, &str)],
    ) -> Result<String, HttpError> {
        let mut request = Self::client()?.request(method.clone(), url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request
            .send()
            .await
            .map_err(|err| HttpError(format!("{method} {url} failed: {err}")))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|err| HttpError(format!("{method} {url} body failed: {err}")))?;
        if !status.is_success() {
            return Err(HttpError(format!("{method} {url} returned {status}: {text}")));
        }
        Ok(text)
    }
}
