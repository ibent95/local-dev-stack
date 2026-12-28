"""The complete set of values exposed to the landing page."""

from dataclasses import dataclass
from html import escape


@dataclass(frozen=True)
class GreetResponse:
    """Values rendered into ``templates/index.html``."""

    hostname: str
    name: str
    greeting: str | None
    keycloak_enabled: bool = False
    auth_name: str | None = None
    logout_token: str = ""

    @classmethod
    def build(
        cls,
        hostname: str,
        name: str | None,
        auth: dict | None = None,
    ) -> "GreetResponse":
        auth = auth or {
            "auth_enabled": False,
            "signed_in": False,
            "user_name": "",
            "logout_token": "",
        }
        signed_in = bool(auth.get("signed_in"))
        return cls(
            hostname=hostname,
            name=name or "",
            greeting=name,
            keycloak_enabled=bool(auth.get("auth_enabled")),
            auth_name=str(auth.get("user_name") or "") if signed_in else None,
            logout_token=str(auth.get("logout_token") or "") if signed_in else "",
        )


def _auth_block(page: GreetResponse) -> str:
    if not page.keycloak_enabled:
        return ""
    if page.auth_name:
        name = escape(page.auth_name)
        token = escape(page.logout_token, quote=True)
        return (
            f'<p class="signed-in">Signed in as <strong>{name}</strong>.</p>\n'
            '      <div class="hero-actions">\n'
            '        <a class="button button--ghost" href="/auth/me">View identity</a>\n'
            '        <form method="post" action="/auth/logout">\n'
            f'          <input type="hidden" name="token" value="{token}">\n'
            '          <button class="button button--ghost" type="submit">Sign out</button>\n'
            "        </form>\n"
            "      </div>"
        )
    return (
        '<div class="hero-actions">\n'
        '        <a class="button button--ghost" href="/auth/login">Sign in with Keycloak</a>\n'
        "      </div>"
    )


def _result_block(page: GreetResponse) -> str:
    if not page.greeting:
        return ""
    name = escape(page.greeting)
    return (
        '<p class="result" role="status">\n'
        f"        The controller received <strong>{name}</strong> and redirected back\n"
        "        here with the query string, so a refresh repeats it safely.\n"
        "      </p>"
    )


def render_page(template: str, page: GreetResponse) -> str:
    """Replace the template placeholders with escaped values."""
    display = escape(page.name) if page.name else "world"
    return (
        template.replace("{{host}}", escape(page.hostname))
        .replace("{{display_name}}", display)
        .replace("{{name}}", escape(page.name, quote=True))
        .replace("{{auth_block}}", _auth_block(page))
        .replace("{{result_block}}", _result_block(page))
    )
