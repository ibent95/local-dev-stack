package com.example.bootstrap;

import com.example.shared.CacheBackend;
import com.example.shared.Database;
import com.example.shared.KeycloakService;
import com.example.shared.LdapService;
import com.example.shared.RateLimiter;
import com.example.shared.RedisService;
import com.example.shared.SearchService;
import com.example.shared.StorageBackend;

/** Services built once at startup and shared by every servlet. */
public record Services(
        Database database,
        CacheBackend cache,
        RedisService redis,
        StorageBackend storage,
        LdapService ldap,
        SearchService search,
        KeycloakService keycloak,
        RateLimiter limiter,
        String hostname,
        String page) {
}
