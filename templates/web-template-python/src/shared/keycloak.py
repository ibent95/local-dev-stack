"""Keycloak OIDC login (authorization code + PKCE) and opaque sessions.

The login transaction and the session live in the configured cache. Tokens are
never persisted: only the subject, display name, realm roles and a CSRF token
for logout are stored with the opaque session id.
"""

import base64
import hashlib
import hmac
import json
import secrets
import time
from urllib.parse import urlencode

from config.keycloak import Keycloak as KeycloakConfig

from .http import HttpService

_DIGEST_INFO_SHA256 = bytes.fromhex("3031300d060960864801650304020105000420")


class KeycloakError(RuntimeError):
    """A login failure mapped to an HTTP status by the auth controller."""

    def __init__(self, kind: str, message: str) -> None:
        super().__init__(message)
        self.kind = kind


def _b64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def _b64url_decode(value: str) -> bytes:
    return base64.urlsafe_b64decode(value + "=" * (-len(value) % 4))


class KeycloakService:
    """OIDC discovery, login, callback, session lookup and logout."""

    flow_cookie = "kc_flow"
    session_cookie = "kc_session"

    def __init__(self, config: KeycloakConfig, http: HttpService | None = None) -> None:
        self.config = config
        self.http = http or HttpService(float(config.timeout))
        self._jwks: list[dict] | None = None
        self._discover()

    def _discover(self) -> None:
        url = self.config.internal_issuer + "/.well-known/openid-configuration"
        try:
            result = self.http.request(
                "GET", url, timeout=float(self.config.timeout)
            )
        except RuntimeError as error:
            raise KeycloakError(
                "unavailable", f"Keycloak discovery failed: {error}"
            ) from error
        if result.status != 200:
            raise KeycloakError(
                "unavailable", f"Keycloak discovery returned {result.status}"
            )
        try:
            metadata = json.loads(result.body)
            self._authorization_endpoint = self._public(
                metadata["authorization_endpoint"]
            )
            self._token_endpoint = metadata["token_endpoint"]
            self._end_session_endpoint = self._public(metadata["end_session_endpoint"])
            self._jwks_uri = metadata["jwks_uri"]
        except (ValueError, KeyError, TypeError) as error:
            raise KeycloakError(
                "unavailable", "Keycloak discovery metadata is incomplete"
            ) from error

    def _public(self, url: str) -> str:
        if url.startswith(self.config.internal_issuer):
            return self.config.issuer + url[len(self.config.internal_issuer):]
        return url

    def matches_issuer(self, value: str) -> bool:
        return value in (self.config.issuer, self.config.internal_issuer)

    def _cookie(
        self,
        name: str,
        value: str,
        path: str,
        max_age: int,
        secure: bool,
    ) -> str:
        cookie = f"{name}={value}; Path={path}; HttpOnly; SameSite=Lax; Max-Age={max_age}"
        if secure:
            cookie += "; Secure"
        return cookie

    def _secure(self) -> bool:
        return self.config.redirect_uri.startswith("https://")

    def clear_flow_cookie(self) -> str:
        return self._cookie(self.flow_cookie, "", "/auth", 0, self._secure())

    def clear_session_cookie(self) -> str:
        return self._cookie(self.session_cookie, "", "/", 0, self._secure())

    def begin(self, cache) -> tuple[str, str]:
        """Create a login transaction and return the redirect URL and cookie."""
        state = secrets.token_urlsafe(32)
        nonce = secrets.token_urlsafe(32)
        verifier = secrets.token_urlsafe(64)
        challenge = _b64url(hashlib.sha256(verifier.encode()).digest())
        flow_id = secrets.token_urlsafe(32)
        transaction = json.dumps(
            {"state": state, "nonce": nonce, "verifier": verifier}
        ).encode()
        try:
            cache.set(f"keycloak:flow:{flow_id}", transaction, 600)
        except Exception as error:
            raise KeycloakError("unavailable", f"cache write failed: {error}") from error
        params = {
            "response_type": "code",
            "client_id": self.config.client_id,
            "redirect_uri": self.config.redirect_uri,
            "scope": "openid profile",
            "state": state,
            "nonce": nonce,
            "code_challenge": challenge,
            "code_challenge_method": "S256",
        }
        separator = "&" if "?" in self._authorization_endpoint else "?"
        url = self._authorization_endpoint + separator + urlencode(params)
        cookie = self._cookie(self.flow_cookie, flow_id, "/auth", 600, self._secure())
        return url, cookie

    def complete(
        self,
        cache,
        flow_id: str | None,
        state: str | None,
        code: str | None,
        previous_session: str | None = None,
    ) -> str:
        """Verify the callback, exchange the code and return the session cookie."""
        if not flow_id or not state or not code:
            raise KeycloakError("flow", "invalid or expired login")
        flow_key = f"keycloak:flow:{flow_id}"
        try:
            raw = cache.get(flow_key)
            if raw is None:
                raise KeycloakError("flow", "invalid or expired login")
            cache.delete(flow_key)
        except KeycloakError:
            raise
        except Exception as error:
            raise KeycloakError("unavailable", f"cache read failed: {error}") from error
        try:
            transaction = json.loads(raw)
        except ValueError as error:
            raise KeycloakError("flow", "invalid or expired login") from error
        if not hmac.compare_digest(str(transaction.get("state", "")), state):
            raise KeycloakError("flow", "invalid or expired login")

        form = {
            "grant_type": "authorization_code",
            "code": code,
            "redirect_uri": self.config.redirect_uri,
            "client_id": self.config.client_id,
            "code_verifier": str(transaction.get("verifier", "")),
        }
        if self.config.client_secret:
            form["client_secret"] = self.config.client_secret
        try:
            result = self.http.request(
                "POST",
                self._token_endpoint,
                urlencode(form).encode(),
                {"Content-Type": "application/x-www-form-urlencoded"},
                timeout=float(self.config.timeout),
            )
        except RuntimeError as error:
            raise KeycloakError(
                "unavailable", f"Keycloak token request failed: {error}"
            ) from error
        if result.status != 200:
            raise KeycloakError(
                "rejected", f"Keycloak token exchange returned {result.status}"
            )
        try:
            tokens = json.loads(result.body)
        except ValueError as error:
            raise KeycloakError(
                "unavailable", "Keycloak token endpoint returned invalid JSON"
            ) from error
        id_token = tokens.get("id_token")
        if not id_token:
            raise KeycloakError("rejected", "authentication failed")
        claims = self._verify_id_token(id_token, str(transaction.get("nonce", "")))
        roles: list[str] = []
        access_token = tokens.get("access_token")
        if access_token:
            try:
                access_claims = json.loads(_b64url_decode(access_token.split(".")[1]))
                raw_roles = (access_claims.get("realm_access") or {}).get("roles") or []
                roles = list(
                    dict.fromkeys(str(role) for role in raw_roles if isinstance(role, str))
                )[:100]
            except Exception:
                roles = []
        name = (
            claims.get("name")
            or claims.get("preferred_username")
            or claims.get("email")
            or claims.get("sub")
            or ""
        )
        session = {
            "subject": str(claims.get("sub", "")),
            "name": str(name),
            "roles": roles,
            "logout_token": secrets.token_urlsafe(32),
        }
        session_id = secrets.token_urlsafe(32)
        try:
            cache.set(
                f"keycloak:session:{session_id}",
                json.dumps(session).encode(),
                self.config.session_ttl,
            )
            if previous_session:
                cache.delete(f"keycloak:session:{previous_session}")
        except Exception as error:
            raise KeycloakError("unavailable", f"cache write failed: {error}") from error
        return self._cookie(
            self.session_cookie,
            session_id,
            "/",
            self.config.session_ttl,
            self._secure(),
        )

    def session(self, cache, session_id: str | None) -> dict | None:
        """Return the stored session for the opaque cookie, or None."""
        if not session_id:
            return None
        try:
            raw = cache.get(f"keycloak:session:{session_id}")
        except Exception as error:
            raise KeycloakError("unavailable", f"cache read failed: {error}") from error
        if raw is None:
            return None
        try:
            return json.loads(raw)
        except ValueError:
            return None

    def logout(self, cache, session_id: str | None, token: str) -> str | None:
        """Delete the local session and return the provider logout URL, or None."""
        session = self.session(cache, session_id)
        if session is None or not session_id:
            return None
        expected = str(session.get("logout_token", ""))
        if not token or not hmac.compare_digest(expected, token):
            return None
        try:
            cache.delete(f"keycloak:session:{session_id}")
        except Exception as error:
            raise KeycloakError("unavailable", f"cache delete failed: {error}") from error
        params = {
            "client_id": self.config.client_id,
            "post_logout_redirect_uri": self.config.post_logout_redirect_uri,
        }
        separator = "&" if "?" in self._end_session_endpoint else "?"
        return self._end_session_endpoint + separator + urlencode(params)

    def _load_jwks(self, force: bool = False) -> list[dict]:
        if self._jwks is not None and not force:
            return self._jwks
        try:
            result = self.http.request(
                "GET", self._jwks_uri, timeout=float(self.config.timeout)
            )
        except RuntimeError as error:
            raise KeycloakError("unavailable", f"JWKS request failed: {error}") from error
        if result.status != 200:
            raise KeycloakError(
                "unavailable", f"JWKS endpoint returned {result.status}"
            )
        try:
            keys = json.loads(result.body).get("keys", [])
        except (ValueError, AttributeError) as error:
            raise KeycloakError("unavailable", "JWKS endpoint returned invalid JSON") from error
        if not isinstance(keys, list):
            raise KeycloakError("unavailable", "JWKS endpoint returned invalid JSON")
        self._jwks = keys
        return keys

    def _find_key(self, kid: str | None) -> dict:
        for force in (False, True):
            for key in self._load_jwks(force=force):
                if key.get("kty") == "RSA" and (kid is None or key.get("kid") == kid):
                    return key
        raise KeycloakError("rejected", "authentication failed")

    @staticmethod
    def _verify_signature(signing_input: bytes, signature: bytes, key: dict) -> bool:
        try:
            modulus = int.from_bytes(_b64url_decode(key["n"]), "big")
            exponent = int.from_bytes(_b64url_decode(key["e"]), "big")
        except (KeyError, ValueError):
            return False
        size = (modulus.bit_length() + 7) // 8
        if len(signature) != size or size < len(_DIGEST_INFO_SHA256) + 11:
            return False
        message = pow(int.from_bytes(signature, "big"), exponent, modulus).to_bytes(
            size, "big"
        )
        digest = hashlib.sha256(signing_input).digest()
        padding = b"\xff" * (size - 3 - len(_DIGEST_INFO_SHA256) - len(digest))
        expected = b"\x00\x01" + padding + b"\x00" + _DIGEST_INFO_SHA256 + digest
        return hmac.compare_digest(message, expected)

    def _verify_id_token(self, token: str, nonce: str) -> dict:
        parts = token.split(".")
        if len(parts) != 3:
            raise KeycloakError("rejected", "authentication failed")
        try:
            header = json.loads(_b64url_decode(parts[0]))
            claims = json.loads(_b64url_decode(parts[1]))
            signature = _b64url_decode(parts[2])
        except (ValueError, TypeError) as error:
            raise KeycloakError("rejected", "authentication failed") from error
        if header.get("alg") != "RS256":
            raise KeycloakError("rejected", "authentication failed")
        key = self._find_key(header.get("kid"))
        signing_input = f"{parts[0]}.{parts[1]}".encode()
        if not self._verify_signature(signing_input, signature, key):
            raise KeycloakError("rejected", "authentication failed")
        issuer = claims.get("iss")
        if issuer not in (self.config.issuer, self.config.internal_issuer):
            raise KeycloakError("rejected", "authentication failed")
        audience = claims.get("aud")
        audiences = [audience] if isinstance(audience, str) else list(audience or [])
        if self.config.client_id not in audiences:
            raise KeycloakError("rejected", "authentication failed")
        expires = claims.get("exp")
        if not isinstance(expires, (int, float)) or expires <= time.time():
            raise KeycloakError("rejected", "authentication failed")
        if not hmac.compare_digest(str(claims.get("nonce", "")), nonce):
            raise KeycloakError("rejected", "authentication failed")
        return claims


def error_status(kind: str) -> int:
    """HTTP status for a Keycloak error kind."""
    if kind == "flow":
        return 400
    if kind == "rejected":
        return 401
    if kind == "unavailable":
        return 503
    return 500
