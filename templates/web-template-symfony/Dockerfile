# =============================================================================
# PHP web app on lds/php (php-fpm + nginx via supervisord, global configs).
# Uses the GLOBAL default nginx (docroot public/) + supervisord — no local
# config needed.
# =============================================================================
# Local/dev image used by Compose. The prod stage is deferred until the app
# .env strategy is decided.
FROM lds/php:8.6 AS dev

COPY docker/php.ini /usr/local/etc/php/conf.d/99-app.ini
COPY docker/entrypoint.sh /usr/local/bin/lds-app-entrypoint
RUN chmod +x /usr/local/bin/lds-app-entrypoint

ENTRYPOINT ["/usr/local/bin/lds-app-entrypoint"]

CMD ["supervisord", "-c", "/etc/supervisor/supervisord.conf"]

EXPOSE 80