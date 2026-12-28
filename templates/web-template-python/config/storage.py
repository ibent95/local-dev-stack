"""``STORAGE_*`` and ``AWS_*`` settings: describe the local or S3 backend."""

from dataclasses import dataclass
from urllib.parse import urlparse

from .env import ConfigError, setting


@dataclass(frozen=True)
class Storage:
    """Validated storage backend settings."""

    driver: str
    root: str | None = None
    bucket: str | None = None
    region: str | None = None
    endpoint: str | None = None
    access_key: str | None = None
    secret_key: str | None = None
    token: str | None = None


def _validate_endpoint(endpoint: str) -> None:
    parsed = urlparse(endpoint)
    if (
        parsed.scheme not in ("http", "https")
        or not parsed.hostname
        or parsed.username
        or parsed.password
        or parsed.query
        or parsed.fragment
    ):
        raise ConfigError(
            "AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment"
        )


def load() -> Storage:
    """Read STORAGE_DRIVER and the matching backend settings."""
    driver = setting("STORAGE_DRIVER")
    legacy = setting("STORAGE_DISK")
    if driver is None and legacy is not None:
        raise ConfigError(
            "STORAGE_DISK was renamed; set STORAGE_DRIVER to its previous value"
        )
    if driver is not None and legacy is not None and driver.lower() != legacy.lower():
        raise ConfigError(
            "STORAGE_DRIVER and legacy STORAGE_DISK disagree; remove STORAGE_DISK"
        )
    driver = (driver or "local").lower()
    if driver == "local":
        return Storage(
            driver="local",
            root=setting("STORAGE_ROOT") or "data/storage",
        )
    if driver == "s3":
        bucket = setting("AWS_BUCKET")
        if not bucket:
            raise ConfigError("AWS_BUCKET is required for S3 storage")
        access_key = setting("AWS_ACCESS_KEY_ID")
        if not access_key:
            raise ConfigError("AWS_ACCESS_KEY_ID is required for S3 storage")
        secret_key = setting("AWS_SECRET_ACCESS_KEY")
        if not secret_key:
            raise ConfigError("AWS_SECRET_ACCESS_KEY is required for S3 storage")
        endpoint = setting("AWS_ENDPOINT_URL")
        if endpoint:
            _validate_endpoint(endpoint)
        return Storage(
            driver="s3",
            bucket=bucket,
            region=setting("AWS_DEFAULT_REGION") or "us-east-1",
            endpoint=endpoint,
            access_key=access_key,
            secret_key=secret_key,
            token=setting("AWS_SESSION_TOKEN"),
        )
    raise ConfigError("STORAGE_DRIVER must be local or s3")
