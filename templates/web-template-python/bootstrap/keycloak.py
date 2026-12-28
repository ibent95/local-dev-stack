"""Discover the Keycloak provider using validated KEYCLOAK_* settings."""

from config.keycloak import Keycloak as KeycloakConfig
from src.shared import utility
from src.shared.keycloak import KeycloakService


def configure(config: KeycloakConfig | None) -> KeycloakService | None:
    if config is None:
        return None
    if config.allow_insecure_http:
        utility().warn(
            "Keycloak HTTP is explicitly allowed; use it only on a trusted development network"
        )
    return KeycloakService(config)
