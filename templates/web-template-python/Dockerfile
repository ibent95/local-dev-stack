# =============================================================================
# Python web app — live reload via watchfiles, from the shared base lds/python-dev.
#   dev  : docker compose up -d        (bind-mounted source, watchfiles)
#   prod : docker build --target prod  (code baked in, production env)
# =============================================================================
FROM lds/python-dev:3.14 AS base
WORKDIR /app
COPY requirements.txt ./
# Optional pure-Python integrations (PostgreSQL, MySQL, Redis, LDAP).
RUN pip install --no-cache-dir --index-url https://pypi.org/simple -r requirements.txt
COPY . .

FROM base AS dev
EXPOSE 8000
CMD ["watchfiles", "python main.py"]

FROM base AS prod
ENV APP_ENV=production
ENV PORT=8000
EXPOSE 8000
CMD ["python", "main.py"]
