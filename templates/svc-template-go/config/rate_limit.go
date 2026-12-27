package config

import (
	"strconv"
	"strings"
	"time"
)

// RateLimit holds the in-memory write-request throttle settings.
type RateLimit struct {
	Requests    int
	Window      time.Duration
	TrustedHops int
}

// LoadRateLimit reads RATE_LIMIT_REQUESTS, RATE_LIMIT_WINDOW_SECONDS and
// RATE_LIMIT_TRUSTED_HOPS.
func LoadRateLimit() (RateLimit, error) {
	requests, err := wholeNumber("RATE_LIMIT_REQUESTS", 60, 1)
	if err != nil {
		return RateLimit{}, err
	}
	window, err := wholeNumber("RATE_LIMIT_WINDOW_SECONDS", 60, 1)
	if err != nil {
		return RateLimit{}, err
	}
	hops, err := wholeNumber("RATE_LIMIT_TRUSTED_HOPS", 0, 0)
	if err != nil {
		return RateLimit{}, err
	}
	return RateLimit{
		Requests:    requests,
		Window:      time.Duration(window) * time.Second,
		TrustedHops: hops,
	}, nil
}

func wholeNumber(name string, fallback, minimum int) (int, error) {
	value := strings.TrimSpace(Setting(name))
	if value == "" {
		return fallback, nil
	}
	parsed, err := strconv.Atoi(value)
	if err != nil || parsed < minimum {
		if minimum > 0 {
			return 0, invalid("%s must be a whole number of at least %d", name, minimum)
		}
		return 0, invalid("%s must be a non-negative whole number", name)
	}
	return parsed, nil
}
