"""Local filesystem and S3-compatible object storage.

Keys are relative object names such as ``reports/example.txt``; absolute paths,
empty segments, ``.``/``..``, backslashes, colons and control characters are
rejected. S3 requests use path-style URLs and AWS Signature Version 4.
"""

import hashlib
import hmac
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

from config.storage import Storage as StorageConfig


class StorageError(RuntimeError):
    """A storage operation failed."""


class InvalidKeyError(StorageError):
    """The object key is not a safe relative name."""


def validate_key(key: str) -> str:
    """Reject object names that could escape the storage root."""
    if not isinstance(key, str) or not key:
        raise InvalidKeyError("invalid storage key")
    if (
        key.startswith("/")
        or "\\" in key
        or ":" in key
        or any(ord(char) < 32 or ord(char) == 127 for char in key)
    ):
        raise InvalidKeyError("invalid storage key")
    parts = key.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise InvalidKeyError("invalid storage key")
    return key


class LocalStorage:
    """Objects stored as files under ``root``."""

    def __init__(self, root: str) -> None:
        self.root = Path(root)
        self.root.mkdir(parents=True, exist_ok=True)

    def _path(self, key: str) -> Path:
        validate_key(key)
        root = self.root.resolve()
        target = (root / key).resolve()
        if root not in target.parents:
            raise InvalidKeyError("invalid storage key")
        return target

    def put(self, key: str, data: bytes) -> None:
        path = self._path(key)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def get(self, key: str) -> bytes:
        path = self._path(key)
        try:
            return path.read_bytes()
        except FileNotFoundError as error:
            raise StorageError("storage object not found") from error

    def delete(self, key: str) -> None:
        try:
            self._path(key).unlink()
        except FileNotFoundError:
            pass


class S3Storage:
    """Objects stored in an S3-compatible bucket using SigV4 over urllib."""

    def __init__(self, config: StorageConfig) -> None:
        self.bucket = config.bucket or ""
        self.region = config.region or "us-east-1"
        self.endpoint = (
            config.endpoint or f"https://s3.{self.region}.amazonaws.com"
        ).rstrip("/")
        self.access_key = config.access_key or ""
        self.secret_key = config.secret_key or ""
        self.token = config.token

    @staticmethod
    def _sign(key: bytes, value: str) -> bytes:
        return hmac.new(key, value.encode(), hashlib.sha256).digest()

    def _request(self, method: str, key: str, body: bytes | None = None) -> tuple[int, bytes]:
        validate_key(key)
        encoded_bucket = urllib.parse.quote(self.bucket, safe="-_.~")
        encoded_key = urllib.parse.quote(key, safe="/-_.~")
        url = f"{self.endpoint}/{encoded_bucket}/{encoded_key}"
        parts = urllib.parse.urlsplit(url)
        now = datetime.now(timezone.utc)
        amz_date = now.strftime("%Y%m%dT%H%M%SZ")
        date_stamp = now.strftime("%Y%m%d")
        payload_hash = hashlib.sha256(body or b"").hexdigest()
        headers = {
            "host": parts.netloc,
            "x-amz-content-sha256": payload_hash,
            "x-amz-date": amz_date,
        }
        if body is not None:
            headers["content-type"] = "application/octet-stream"
        if self.token:
            headers["x-amz-security-token"] = self.token
        names = sorted(headers)
        canonical_headers = "".join(f"{name}:{headers[name]}\n" for name in names)
        signed_headers = ";".join(names)
        canonical_request = (
            f"{method}\n{parts.path}\n\n{canonical_headers}\n"
            f"{signed_headers}\n{payload_hash}"
        )
        scope = f"{date_stamp}/{self.region}/s3/aws4_request"
        string_to_sign = (
            f"AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n"
            f"{hashlib.sha256(canonical_request.encode()).hexdigest()}"
        )
        signing_key = ("AWS4" + self.secret_key).encode()
        for part in (date_stamp, self.region, "s3", "aws4_request"):
            signing_key = self._sign(signing_key, part)
        signature = hmac.new(
            signing_key, string_to_sign.encode(), hashlib.sha256
        ).hexdigest()
        headers["authorization"] = (
            f"AWS4-HMAC-SHA256 Credential={self.access_key}/{scope}, "
            f"SignedHeaders={signed_headers}, Signature={signature}"
        )
        request = urllib.request.Request(url, data=body, method=method, headers=headers)
        try:
            with urllib.request.urlopen(request, timeout=15) as response:
                return response.status, response.read()
        except urllib.error.HTTPError as error:
            return error.code, error.read()
        except (urllib.error.URLError, OSError) as error:
            raise StorageError(f"storage request failed: {error}") from error

    def put(self, key: str, data: bytes) -> None:
        status, _ = self._request("PUT", key, data)
        if not 200 <= status < 300:
            raise StorageError(f"storage put failed with status {status}")

    def get(self, key: str) -> bytes:
        status, data = self._request("GET", key)
        if status == 404:
            raise StorageError("storage object not found")
        if not 200 <= status < 300:
            raise StorageError(f"storage get failed with status {status}")
        return data

    def delete(self, key: str) -> None:
        status, _ = self._request("DELETE", key)
        if status == 404 or 200 <= status < 300:
            return
        raise StorageError(f"storage delete failed with status {status}")
