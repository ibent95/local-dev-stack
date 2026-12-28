# =============================================================================
# Base image: lds/php:8.6 — PHP 8.6 (php:8.6.1-fpm-trixie) with the LDS global
# php-fpm/nginx/supervisor configs and the extensions the PHP templates use.
# Built from the repo root (./lds.sh build-bases / docker buildx bake php).
# This is the ONE PHP base; the 8.4 base was removed.
# =============================================================================
FROM php:8.6.1-fpm-trixie

USER root

# Runtime/build libs for the bundled extensions. The official image ships the
# PHP source, phpize/php-config, gcc/make and docker-php-ext-install.
RUN apt-get update && apt-get install -y --no-install-recommends \
        nginx supervisor git curl wget unzip ca-certificates gnupg \
        libicu-dev libpng-dev libjpeg-dev libfreetype6-dev libzip-dev \
        libldap2-dev libsasl2-dev libkrb5-dev libpq-dev libssl-dev libonig-dev \
        libxslt1-dev libmemcached-dev librdkafka-dev libffi-dev \
    && docker-php-ext-install -j"$(nproc)" \
        bcmath gd intl ldap mbstring pdo_pgsql pdo_mysql mysqli sockets zip \
        calendar exif ftp gettext pcntl pgsql shmop sysvmsg sysvsem sysvshm xsl ffi \
    && rm -rf /var/lib/apt/lists/*

# PECL extensions present in lds/php:8.6 (redis/memcached/igbinary/msgpack/
# rdkafka/apfd). The official image has no pecl/pear, so build from the PECL
# sources with the bundled phpize/php-config (8.6).
RUN set -eux; \
    mkdir -p /tmp/pecl; cd /tmp/pecl; \
    curl -fsSL https://pecl.php.net/get/redis-6.4.0.tgz -o redis-6.4.0.tgz; \
    curl -fsSL https://pecl.php.net/get/memcached-3.4.0.tgz -o memcached-3.4.0.tgz; \
    curl -fsSL https://pecl.php.net/get/igbinary-3.2.17RC1.tgz -o igbinary-3.2.17RC1.tgz; \
    curl -fsSL https://pecl.php.net/get/msgpack-3.0.1.tgz -o msgpack-3.0.1.tgz; \
    curl -fsSL https://pecl.php.net/get/rdkafka-6.0.5.tgz -o rdkafka-6.0.5.tgz; \
    curl -fsSL https://pecl.php.net/get/apfd-1.0.3.tgz -o apfd-1.0.3.tgz; \
    for pkg in *.tgz; do \
        tar -xzf "$pkg"; \
        src="${pkg%.tgz}"; \
        cd "$src"; \
        if [ "$src" = "igbinary-3.2.17RC1" ]; then \
            igc=$(find . -name igbinary.c -print -quit); \
            sed -i 's/zval_dtor(z)/zval_ptr_dtor(z)/g; s/user_func_name = PG(unserialize_callback_func);/user_func_name = ZSTR_VAL(PG(unserialize_callback_func));/' "$igc"; \
        fi; \
        if [ "$src" = "memcached-3.4.0" ]; then \
            memc=$(find . -name php_memcached.c -print -quit); \
            sess=$(find . -name php_memcached_session.c -print -quit); \
            sed -i 's/XtOffsetOf/offsetof/g; s/zval_dtor(return_value)/zval_ptr_dtor(return_value)/g' "$memc"; \
            sed -i 's/strstr(save_path,/strstr(ZSTR_VAL(save_path),/; s/memcached_servers_parse(save_path)/memcached_servers_parse(ZSTR_VAL(save_path))/; s/%s", save_path)/%s", ZSTR_VAL(save_path))/; s/zend_hash_str_find_ptr(&EG(persistent_list), save_path, plist_key_len)/zend_hash_str_find_ptr(\&EG(persistent_list), ZSTR_VAL(save_path), plist_key_len)/' "$sess"; \
        fi; \
        if [ "$src" = "msgpack-3.0.1" ]; then \
            mp=$(find . -name msgpack_unpack.c -print -quit); \
            sed -i 's/PG(unserialize_callback_func)\[0\]/ZSTR_VAL(PG(unserialize_callback_func))[0]/; s/ZVAL_STRING(&user_func, PG(unserialize_callback_func))/ZVAL_STRING(\&user_func, ZSTR_VAL(PG(unserialize_callback_func)))/' "$mp"; \
        fi; \
        if [ "$src" = "rdkafka-6.0.5" ]; then \
            rdk=$(find . -name php_rdkafka_priv.h -print -quit); \
            find . \( -name '*.c' -o -name '*.h' \) -exec sed -i 's/XtOffsetOf/offsetof/g; s/zval_dtor(/zval_ptr_dtor(/g' {} + ; \
            printf '\n#ifndef EMPTY_SWITCH_DEFAULT_CASE\n#define EMPTY_SWITCH_DEFAULT_CASE() default: break\n#endif\n' >> "$rdk"; \
        fi; \
        /usr/local/bin/phpize; \
        ./configure --with-php-config=/usr/local/bin/php-config; \
        make -j"$(nproc)"; \
        make install; \
        cd ..; \
    done; \
    docker-php-ext-enable igbinary memcached msgpack redis rdkafka apfd; \
    cd /; rm -rf /tmp/pecl

# Node 20 + npm (same major as lds/php:8.6) for the mass-vhost/build tooling.
RUN curl -fsSL https://deb.nodesource.com/setup_20.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*

# FPM pool: the global nginx config (configs/php-app/nginx.conf) uses the
# /run/php/php8.4-fpm.sock path (compat shim); keep the same socket path so
# the LDS global configs/templates keep working.
RUN mkdir -p /run/php /run/nginx /etc/supervisor/conf.d /tmp/opcache-file \
    && chown -R www-data:www-data /run/php /run/nginx /tmp/opcache-file \
    && sed -ri \
        's#^;?[[:space:]]*listen[[:space:]]*=.*#listen = /run/php/php8.4-fpm.sock#' \
        /usr/local/etc/php-fpm.d/www.conf \
    && grep -q '^listen = ' /usr/local/etc/php-fpm.d/www.conf \
        || echo 'listen = /run/php/php8.4-fpm.sock' >> /usr/local/etc/php-fpm.d/www.conf \
    && sed -ri \
        '/^listen /alisten.mode = 0666\nlisten.owner = www-data\nlisten.group = www-data' \
        /usr/local/etc/php-fpm.d/www.conf \
    && sed -ri \
        's#^user = .*#user = www-data#; s#^group = .*#group = www-data#' \
        /usr/local/etc/php-fpm.d/www.conf \
    && rm -f /etc/nginx/sites-enabled/default

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
COPY assets/supersonic/v0.2.46/supercronic-linux-amd64 /usr/local/bin/supercronic
RUN chmod +x /usr/local/bin/supercronic

COPY configs/php-app/supervisord.conf /etc/supervisor/supervisord.conf
COPY configs/php-app/nginx.conf /etc/nginx/conf.d/default.conf

WORKDIR /var/www/html

ENV ENABLE_PHP=true \
    ENABLE_NGINX=true \
    ENABLE_CRON=false

EXPOSE 80
CMD ["supervisord", "-c", "/etc/supervisor/supervisord.conf"]