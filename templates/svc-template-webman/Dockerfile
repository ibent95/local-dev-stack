# =============================================================================
# Webman (workerman) - a long-running PHP HTTP server (NOT php-fpm), so no nginx.
# Based on lds/php, which already ships pcntl (required by Workerman).
# Listens on :8787.
# =============================================================================
FROM lds/php:8.6 AS base
WORKDIR /app

FROM base AS dev
EXPOSE 8787
CMD ["php", "start.php", "start"]

FROM base AS prod
COPY src/ /app
RUN composer install --no-dev --no-interaction --no-progress --prefer-dist --optimize-autoloader
EXPOSE 8787
CMD ["php", "start.php", "start"]
