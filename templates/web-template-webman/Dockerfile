# =============================================================================
# Webman (workerman) — long-running PHP server on :8787 (no php-fpm/nginx).
# =============================================================================
FROM lds/php:8.6 AS base
USER root
RUN docker-php-ext-install pcntl

FROM base AS dev
WORKDIR /app
COPY src/ /app
RUN composer install --no-interaction --no-progress --prefer-dist
EXPOSE 8787
CMD ["php", "start.php", "start"]

FROM base AS prod
WORKDIR /app
COPY src/ /app
RUN composer install --no-dev --no-interaction --prefer-dist --optimize-autoloader
EXPOSE 8787
CMD ["php", "start.php", "start"]