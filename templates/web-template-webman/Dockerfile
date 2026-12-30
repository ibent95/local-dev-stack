# =============================================================================
# Webman (workerman) - long-running PHP server on :8787 (no php-fpm/nginx).
# lds/php already ships pcntl, which Workerman needs.
#   dev  : docker compose up -d        (bind-mounted project root, vendor in a volume)
#   prod : docker build --target prod  (code + prod dependencies baked in)
# =============================================================================
FROM lds/php:8.6 AS base
WORKDIR /app

FROM base AS dev
COPY . /app
RUN composer install --no-interaction --no-progress --prefer-dist
EXPOSE 8787
CMD ["php", "start.php", "start"]

FROM base AS prod
COPY . /app
RUN composer install --no-dev --no-interaction --no-progress --prefer-dist --optimize-autoloader
EXPOSE 8787
CMD ["php", "start.php", "start"]
