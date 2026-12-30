# =============================================================================
# FastAPI - dev (uvicorn --reload) and prod (uvicorn) from lds/python-dev.
#   dev  : docker compose up -d        (bind-mounted source, uvicorn reload)
#   prod : docker build --target prod  (code + production dependencies baked in)
# =============================================================================
FROM lds/python-dev:3.14 AS base
WORKDIR /app
COPY requirements.txt ./
RUN pip install --no-cache-dir --index-url https://pypi.org/simple -r requirements.txt
COPY . .

FROM base AS dev
EXPOSE 8000
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8000", "--reload"]

FROM base AS prod
ENV APP_ENV=production
EXPOSE 8000
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8000"]
