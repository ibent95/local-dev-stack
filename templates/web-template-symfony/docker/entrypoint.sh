#!/bin/sh
set -e

cd /var/www/html

# A fresh checkout may not have vendor/ installed.
if [ ! -f vendor/autoload.php ]; then
    composer install --no-interaction --prefer-dist --no-progress
fi

# AssetMapper build and cache warmup are intentionally not done here: they
# block on the Windows bind mount / 9p filesystem. Build them on the host with
# `php bin/console asset:compile` + `cache:warmup` after pulling changes.

exec "$@"