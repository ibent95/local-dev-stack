"""Connect and bind the optional LDAP directory at startup."""

from config.ldap import Ldap as LdapConfig
from src.shared import utility
from src.shared.ldap import LdapService


def configure(config: LdapConfig | None) -> LdapService | None:
    if config is None:
        return None
    if config.insecure:
        utility().warn("LDAP is using an explicitly allowed plaintext connection")
    service = LdapService(config)
    service.probe()
    return service
