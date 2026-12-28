"""Optional LDAP directory connection probe and search helper."""

from urllib.parse import urlparse

from config.ldap import Ldap as LdapConfig


class LdapError(RuntimeError):
    """An LDAP operation failed."""


class LdapService:
    """Connects, optionally starts TLS, and binds with the configured account."""

    def __init__(self, config: LdapConfig) -> None:
        self.config = config
        parsed = urlparse(config.url)
        self.host = parsed.hostname or ""
        self.port = parsed.port or (636 if parsed.scheme == "ldaps" else 389)
        self.tls = parsed.scheme == "ldaps"

    def _redact(self, message: str) -> str:
        if self.config.bind_password:
            message = message.replace(self.config.bind_password, "[redacted]")
        return message

    def connect(self):
        """Return an open, bound ldap3 connection; the caller unbinds it."""
        try:
            import ldap3
        except ImportError as error:
            raise LdapError(
                "LDAP support requires the 'ldap3' package (pip install -r requirements.txt)"
            ) from error
        server = ldap3.Server(
            self.host,
            port=self.port,
            use_ssl=self.tls,
            connect_timeout=self.config.timeout,
            get_info=ldap3.NONE,
        )
        try:
            connection = ldap3.Connection(
                server,
                user=self.config.bind_dn,
                password=self.config.bind_password,
                receive_timeout=self.config.timeout,
                auto_bind=False,
                raise_exceptions=True,
            )
            connection.open()
            if self.config.starttls:
                connection.start_tls()
            connection.bind()
            return connection
        except Exception as error:
            raise LdapError(
                "LDAP connection failed: " + self._redact(str(error))
            ) from error

    def probe(self) -> None:
        """Connect and bind, then close; raise LdapError on failure."""
        connection = self.connect()
        connection.unbind()
