import socket
from urllib.parse import quote

from fastapi import FastAPI, Query, Request
from fastapi.responses import HTMLResponse, PlainTextResponse, RedirectResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates

# FastAPI framework (Python). Web variant - server-rendered HTML via Jinja2.
app = FastAPI(title="web-template-fastapi")
templates = Jinja2Templates(directory="templates")
app.mount("/static", StaticFiles(directory="static"), name="static")

MAX_NAME_LENGTH = 60


def validate_name(raw_name: str | None) -> str:
    name = (raw_name or "").strip()
    if not name:
        raise ValueError("Please enter a name.")
    if len(name) > MAX_NAME_LENGTH:
        raise ValueError("Please use 60 characters or fewer.")
    return name


def render_page(
    request: Request,
    name: str = "",
    error: str | None = None,
    status_code: int = 200,
):
    return templates.TemplateResponse(
        request=request,
        name="index.html",
        context={
            "hostname": socket.gethostname(),
            "name": name,
            "display_name": name or "world",
            "error": error,
        },
        status_code=status_code,
    )


@app.get("/health", response_class=PlainTextResponse)
def health() -> str:
    return "ok"


@app.get("/", response_class=HTMLResponse)
def index(request: Request, name: list[str] | None = Query(default=None)):
    raw_name = None
    if name:
        if len(name) > 1:
            return render_page(
                request, error="Please provide a single name.", status_code=400
            )
        raw_name = name[0]

    display_name = ""
    error = None
    if raw_name is not None and raw_name.strip():
        try:
            display_name = validate_name(raw_name)
        except ValueError as exc:
            error = str(exc)

    return render_page(
        request,
        name=display_name,
        error=error,
        status_code=400 if error else 200,
    )


# Minimal form handler: validate the input, then redirect back to `GET /`
# with the name in the query string (Post/Redirect/Get).
@app.post("/greet")
async def greet(request: Request):
    form = await request.form()
    values = form.getlist("name")
    if len(values) > 1:
        return render_page(
            request, error="Please provide a single name.", status_code=400
        )

    try:
        name = validate_name(values[0] if values else None)
    except ValueError as exc:
        return render_page(request, error=str(exc), status_code=400)

    return RedirectResponse(
        url=f"/?name={quote(name, safe='')}",
        status_code=303,
    )
