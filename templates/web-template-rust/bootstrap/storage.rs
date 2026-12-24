use std::path::Path;

use opendal::{services, Operator};

use crate::config::storage::{validate_endpoint, StorageConfig, StorageSettings};
use crate::config::invalid;
use crate::shared::storage::Storage;

/// Configure the shared storage once at startup.
pub fn configure() -> Result<Storage, Box<dyn std::error::Error>> {
    match StorageSettings::from_env()?.storage()? {
        StorageConfig::Local { root } => local(Path::new(&root)),
        StorageConfig::S3 {
            bucket,
            region,
            endpoint,
            access_key,
            secret_key,
            token,
        } => s3(
            &bucket,
            &region,
            endpoint.as_deref(),
            &access_key,
            &secret_key,
            token.as_deref(),
        ),
    }
}

/// Paths may be relative to the application working directory.
pub fn local(root: &Path) -> Result<Storage, Box<dyn std::error::Error>> {
    let root = if root.is_absolute() {
        root.to_path_buf()
    } else {
        std::env::current_dir()?.join(root)
    };
    let root = root
        .to_str()
        .ok_or_else(|| invalid("STORAGE_ROOT must be UTF-8"))?;
    let operator = Operator::new(services::Fs::default().root(root))?;
    Ok(Storage::new(operator))
}

fn s3(
    bucket: &str,
    region: &str,
    endpoint: Option<&str>,
    access_key: &str,
    secret_key: &str,
    token: Option<&str>,
) -> Result<Storage, Box<dyn std::error::Error>> {
    if let Some(endpoint) = endpoint {
        validate_endpoint(endpoint)?;
    }

    crate::shared::tls::init()?;
    opendal_http_transport_reqwest::install_default();
    let mut builder = services::S3::default()
        .bucket(bucket)
        .region(region)
        .access_key_id(access_key)
        .secret_access_key(secret_key)
        .disable_config_load()
        .disable_ec2_metadata();
    if let Some(endpoint) = endpoint {
        builder = builder.endpoint(endpoint);
    }
    if let Some(token) = token {
        builder = builder.session_token(token);
    }
    Ok(Storage::new(Operator::new(builder)?))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn s3_rejects_invalid_endpoints_without_revealing_credentials() {
        let err = match s3(
            "bucket",
            "us-east-1",
            Some("http://user:secret@host"),
            "key",
            "secret",
            None,
        ) {
            Ok(_) => panic!("credential-bearing endpoint must be rejected"),
            Err(err) => err.to_string(),
        };
        assert!(err.contains("AWS_ENDPOINT_URL"));
        assert!(!err.contains("secret"));
    }

    #[actix_web::test]
    async fn s3_storage_sends_signed_requests() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut request = Vec::new();
            let mut buf = [0; 1024];
            let header_end = loop {
                let count = stream.read(&mut buf).unwrap();
                assert_ne!(count, 0, "S3 request ended before its headers");
                request.extend_from_slice(&buf[..count]);
                if let Some(position) = request.windows(4).position(|part| part == b"\r\n\r\n") {
                    break position + 4;
                }
            };
            let headers = String::from_utf8_lossy(&request[..header_end]).to_ascii_lowercase();
            let length = headers
                .lines()
                .find_map(|line| line.strip_prefix("content-length:"))
                .unwrap()
                .trim()
                .parse::<usize>()
                .unwrap();
            while request.len() < header_end + length {
                let count = stream.read(&mut buf).unwrap();
                assert_ne!(count, 0, "S3 request ended before its body");
                request.extend_from_slice(&buf[..count]);
            }
            assert!(headers.starts_with("put /bucket/example.txt "));
            assert!(headers.contains("authorization: aws4-hmac-sha256 "));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nETag: \"test\"\r\nConnection: close\r\n\r\n")
                .unwrap();
        });

        let storage = s3(
            "bucket",
            "us-east-1",
            Some(&endpoint),
            "test-key",
            "test-secret",
            None,
        )
        .unwrap();
        storage.put("example.txt", b"hello".to_vec()).await.unwrap();
        server.join().unwrap();
    }
}
