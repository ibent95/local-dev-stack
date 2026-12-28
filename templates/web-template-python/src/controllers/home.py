"""Home page controller: GET / and the POST /greet round trip."""

from urllib.parse import parse_qs, urlencode

from src.requests.greet import GreetQuery, GreetRequest, RequestError
from src.responses.greet import GreetResponse, render_page
from src.shared.session import auth_context

Response = tuple[int, dict, bytes]


def index(services, page: str, request) -> Response:
    """Render the landing page with the optional name and signed-in identity."""
    name = GreetQuery(request.query).validated_name()
    cookie = (
        request.cookies.get(services.keycloak.session_cookie)
        if services.keycloak is not None
        else None
    )
    auth = auth_context(cookie, services.keycloak, services.cache)
    response = GreetResponse.build(services.hostname, name, auth)
    headers = {"Content-Type": "text/html; charset=utf-8"}
    if services.keycloak is not None:
        headers["Cache-Control"] = "no-store"
    return 200, headers, render_page(page, response).encode()


def greet(services, request) -> Response:
    """Validate the form and redirect back with the name (Post/Redirect/Get)."""
    try:
        fields = parse_qs(
            request.body.decode("utf-8"), keep_blank_values=True, strict_parsing=False
        )
    except UnicodeDecodeError as error:
        raise RequestError(400, "invalid form") from error
    name = GreetRequest(fields).validated_name()
    return 303, {"Location": "/?" + urlencode({"name": name})}, b""
