package config

import (
	"net"
	"net/url"
	"strings"
)

// Redis holds the resolved Redis connection URL.
type Redis struct {
	URL string
}

// LoadRedis resolves REDIS_*. It returns nil when Redis is disabled and not
// required by CACHE_DRIVER=redis.
func LoadRedis(requiredForCache bool) (*Redis, error) {
	enabled, err := Bool("REDIS_ENABLED", false)
	if err != nil {
		return nil, err
	}
	if !enabled && !requiredForCache {
		return nil, nil
	}
	if value := Setting("REDIS_URL"); value != "" {
		parsed, err := url.Parse(value)
		if err != nil || (parsed.Scheme != "redis" && parsed.Scheme != "rediss") || parsed.Host == "" {
			return nil, invalid("REDIS_URL must be a redis:// or rediss:// URL")
		}
		if parsed.User != nil && parsed.User.Username() != "" {
			if _, ok := parsed.User.Password(); !ok {
				return nil, invalid("REDIS_URL requires a password with its username")
			}
		}
		return &Redis{URL: value}, nil
	}
	username := Setting("REDIS_USERNAME")
	password := Setting("REDIS_PASSWORD")
	if username != "" && password == "" {
		return nil, invalid("REDIS_PASSWORD is required when REDIS_USERNAME is set")
	}
	database := Setting("REDIS_DATABASE")
	if database == "" {
		database = "0"
	}
	parsedDB, err := parseNonNegative(database)
	if err != nil {
		return nil, invalid("REDIS_DATABASE must be a non-negative integer")
	}
	host := Setting("REDIS_HOST")
	if host == "" {
		host = "redis"
	}
	if strings.ContainsAny(host, "/?#@ ") {
		return nil, invalid("REDIS_HOST must be a valid hostname or IP address")
	}
	port, err := Port("REDIS_PORT", 6379)
	if err != nil {
		return nil, err
	}
	address := url.URL{Scheme: "redis", Host: net.JoinHostPort(host, itoa(port)), Path: "/" + itoa(parsedDB)}
	if username != "" {
		address.User = url.UserPassword(username, password)
	} else if password != "" {
		address.User = url.UserPassword("", password)
	}
	return &Redis{URL: address.String()}, nil
}

func parseNonNegative(value string) (int, error) {
	result := 0
	if value == "" {
		return 0, nil
	}
	for _, char := range value {
		if char < '0' || char > '9' {
			return 0, invalid("not a non-negative integer")
		}
		result = result*10 + int(char-'0')
		if result > 1<<16 {
			return 0, invalid("out of range")
		}
	}
	return result, nil
}

func itoa(value int) string {
	if value == 0 {
		return "0"
	}
	var digits []byte
	for value > 0 {
		digits = append([]byte{byte('0' + value%10)}, digits...)
		value /= 10
	}
	return string(digits)
}
