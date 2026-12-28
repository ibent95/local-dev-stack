use std::fmt;

use opendal::Operator;

#[derive(Debug)]
pub enum StorageError {
    InvalidKey,
    Backend(opendal::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey => write!(f, "invalid storage key"),
            Self::Backend(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidKey => None,
            Self::Backend(err) => Some(err),
        }
    }
}

impl From<opendal::Error> for StorageError {
    fn from(err: opendal::Error) -> Self {
        Self::Backend(err)
    }
}

/// The same object API for local files and S3-compatible storage.
#[derive(Clone)]
pub struct Storage {
    operator: Operator,
}

impl Storage {
    pub(crate) fn new(operator: Operator) -> Self {
        Self { operator }
    }

    pub async fn put(&self, key: &str, bytes: Vec<u8>) -> Result<(), StorageError> {
        validate_key(key)?;
        self.operator.write(key, bytes).await?;
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        validate_key(key)?;
        Ok(self.operator.read(key).await?.to_vec())
    }

    pub async fn delete(&self, key: &str) -> Result<(), StorageError> {
        validate_key(key)?;
        self.operator.delete(key).await?;
        Ok(())
    }
}

fn validate_key(key: &str) -> Result<(), StorageError> {
    if key.is_empty()
        || key.contains(['\\', ':'])
        || key.bytes().any(|byte| byte.is_ascii_control())
        || key
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(StorageError::InvalidKey);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[actix_web::test]
    async fn local_storage_round_trips_and_rejects_unsafe_keys() {
        let root = tempfile::tempdir().unwrap();
        let storage = crate::bootstrap::storage::local(root.path()).unwrap();
        storage
            .put("reports/hello.txt", b"hello".to_vec())
            .await
            .unwrap();
        assert_eq!(storage.get("reports/hello.txt").await.unwrap(), b"hello");
        for key in [
            "../outside",
            "/absolute",
            "a/../outside",
            "a//b",
            "C:\\outside",
            "",
        ] {
            assert!(matches!(
                storage.put(key, Vec::new()).await,
                Err(StorageError::InvalidKey)
            ));
        }
        storage.delete("reports/hello.txt").await.unwrap();
        storage.delete("reports/hello.txt").await.unwrap();
        assert!(matches!(
            storage.get("reports/hello.txt").await,
            Err(StorageError::Backend(_))
        ));
    }
}
