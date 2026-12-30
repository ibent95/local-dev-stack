# =============================================================================
# Slim web app on lds/php (php-fpm + nginx via supervisord, global configs).
# Uses the GLOBAL default nginx (docroot public/) + supervisord - no local
# config needed.
#   dev  : docker compose up -d        (bind-mounted project root, vendor in a volume)
#   prod : docker build --target prod  (code + prod dependencies baked in)
# =============================================================================
FROM lds/php:8.6 AS base
WORKDIR /var/www/html

FROM base AS dev
COPY . /var/www/html
RUN composer install --no-interaction --no-progress --prefer-dist
EXPOSE 80

FROM base AS prod
COPY . /var/www/html
RUN composer install --no-dev --no-interaction --no-progress --prefer-dist --optimize-autoloader
EXPOSE 80
