use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{now_millis, CacheError};

#[derive(Clone)]
pub(super) struct FileCache {
    root: PathBuf,
}

impl FileCache {
    pub(super) fn new(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        Ok(Self {
            root: root.to_path_buf(),
        })
    }

    pub(super) async fn get(&self, key: String) -> Result<Option<Vec<u8>>, CacheError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || with_lock(&root, || read_entry(&root, &key)))
        .await
        .map_err(|err| io::Error::other(format!("file cache task failed: {err}")))?
    }

    pub(super) async fn set(
        &self,
        key: String,
        value: Vec<u8>,
        expires_at: Option<i64>,
    ) -> Result<(), CacheError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            with_lock(&root, || {
                let mut temp = tempfile::NamedTempFile::new_in(&root)?;
                temp.write_all(&expires_at.unwrap_or(-1).to_be_bytes())?;
                temp.write_all(&value)?;
                temp.persist(root.join(key)).map_err(|err| err.error)?;
                Ok(())
            })
        })
        .await
        .map_err(|err| io::Error::other(format!("file cache task failed: {err}")))?
    }

    pub(super) async fn delete(&self, key: String) -> Result<(), CacheError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            with_lock(&root, || match fs::remove_file(root.join(key)) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(err) => Err(err.into()),
            })
        })
        .await
        .map_err(|err| io::Error::other(format!("file cache task failed: {err}")))?
    }

    pub(super) async fn delete_if_value(&self, key: String, value: Vec<u8>) -> Result<bool, CacheError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            with_lock(&root, || {
                if read_entry(&root, &key)?.as_deref() != Some(value.as_slice()) {
                    return Ok(false);
                }
                fs::remove_file(root.join(key))?;
                Ok(true)
            })
        })
        .await
        .map_err(|err| io::Error::other(format!("file cache task failed: {err}")))?
    }
}

fn read_entry(root: &Path, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
    let path = root.join(key);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let header: [u8; 8] = bytes
        .get(..8)
        .ok_or(CacheError::Corrupt("cache file has an invalid header"))?
        .try_into()
        .expect("header length checked");
    let expires_at = i64::from_be_bytes(header);
    if expires_at < -1 {
        return Err(CacheError::Corrupt("cache file has an invalid expiration"));
    }
    if expires_at >= 0 && expires_at <= now_millis()? {
        fs::remove_file(path)?;
        return Ok(None);
    }
    Ok(Some(bytes[8..].to_vec()))
}

fn with_lock<T>(root: &Path, operation: impl FnOnce() -> Result<T, CacheError>) -> Result<T, CacheError> {
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join(".lds-cache.lock"))?;
    lock.lock()?;
    operation()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::shared::cache::{Cache, CacheError};

    #[actix_web::test]
    async fn file_cache_expires_overwrites_and_isolates_namespaces() {
        let root = tempfile::tempdir().unwrap();
        let cache = Cache::file(root.path(), "first".into()).unwrap();
        let other = Cache::file(root.path(), "second".into()).unwrap();
        cache.set("../key", b"\0first", Some(Duration::from_millis(500))).await.unwrap();
        assert_eq!(cache.get("../key").await.unwrap(), Some(b"\0first".to_vec()));
        assert_eq!(other.get("../key").await.unwrap(), None);
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert!(!cache.delete_if_value("../key", b"\0first").await.unwrap());
        assert_eq!(cache.get("../key").await.unwrap(), None);
        cache.set("../key", b"new", None).await.unwrap();
        assert_eq!(cache.get("../key").await.unwrap(), Some(b"new".to_vec()));
        cache.delete("../key").await.unwrap();
        cache.delete("../key").await.unwrap();
        assert_eq!(cache.get("../key").await.unwrap(), None);
    }

    #[actix_web::test]
    async fn concurrent_writes_never_leave_partial_entries() {
        let root = tempfile::tempdir().unwrap();
        let cache = Cache::file(root.path(), "test".into()).unwrap();
        let mut tasks = Vec::new();
        for index in 0..12u8 {
            let cache = cache.clone();
            tasks.push(tokio::spawn(async move {
                cache.set("key", &vec![index; 1024], None).await.unwrap();
                let value = cache.get("key").await.unwrap().unwrap();
                assert_eq!(value.len(), 1024);
                assert!(value.iter().all(|byte| *byte == value[0]));
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }
    }

    #[actix_web::test]
    async fn concurrent_conditional_deletes_consume_an_entry_once() {
        let root = tempfile::tempdir().unwrap();
        let cache = Cache::file(root.path(), "test".into()).unwrap();
        cache.set("key", b"value", None).await.unwrap();
        assert!(!cache.delete_if_value("key", b"wrong").await.unwrap());
        let mut tasks = Vec::new();
        for _ in 0..12 {
            let cache = cache.clone();
            tasks.push(tokio::spawn(async move {
                cache.delete_if_value("key", b"value").await.unwrap()
            }));
        }
        let mut deleted = 0;
        for task in tasks {
            deleted += usize::from(task.await.unwrap());
        }
        assert_eq!(deleted, 1);
        assert_eq!(cache.get("key").await.unwrap(), None);
    }

    #[actix_web::test]
    async fn damaged_entries_are_reported_instead_of_being_treated_as_misses() {
        let root = tempfile::tempdir().unwrap();
        let cache = Cache::file(root.path(), "test".into()).unwrap();
        std::fs::write(root.path().join(cache.key("key").unwrap()), b"bad").unwrap();
        assert!(matches!(cache.get("key").await, Err(CacheError::Corrupt(_))));
    }
}
