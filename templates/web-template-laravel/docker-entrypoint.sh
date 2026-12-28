#!/bin/sh
set -e
cd /var/www/html

# First run on a fresh checkout: create .env from the example and app key.
if [ ! -f .env ]; then
    cp .env.example .env
fi
if ! grep -q '^APP_KEY=base64:' .env; then
    php artisan key:generate --force
fi

exec "$@"
