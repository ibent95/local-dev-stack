"""Build the local or S3-compatible storage backend."""

from config.storage import Storage as StorageConfig
from src.shared.storage import LocalStorage, S3Storage


def configure(config: StorageConfig):
    if config.driver == "local":
        return LocalStorage(config.root or "data/storage")
    if config.driver == "s3":
        return S3Storage(config)
    raise RuntimeError(f"unsupported storage driver {config.driver!r}")
