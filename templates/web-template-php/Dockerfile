# =============================================================================
# PHP web app on the shared base lds/php (php-fpm + nginx + supervisord).
#   dev  : docker compose up -d        (bind-mounted source, docroot public/)
#   prod : docker build --target prod  (code baked in, production env)
# =============================================================================
FROM lds/php:8.6 AS base
USER root
# SQLite (pdo_sqlite) and the FPM pool/socket are provided by the 8.6 base.

FROM base AS dev
EXPOSE 80

FROM base AS prod
COPY . /var/www/html
RUN mkdir -p /var/www/html/data/cache /var/www/html/data/metrics \
        /var/www/html/data/ratelimit /var/www/html/data/storage \
    && chown -R www-data:www-data /var/www/html/data
ENV APP_ENV=production
EXPOSE 80
