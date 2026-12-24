// Package config turns environment variables into validated values and never
// opens a connection. Each module reads its own variables; this file holds the
// readers and validators they share.
package config

import (
	"fmt"
	"net"
	"net/url"
	"os"
	"strconv"
	"strings"
)

// Setting returns the value of name trimmed, or "" when unset or empty.
func Setting(name string) string {
	return strings.TrimSpace(os.Getenv(name))
}

func invalid(format string, args ...any) error {
	return fmt.Errorf(format, args...)
}

// Bool reads name as true/false (or 1/0) and falls back to fallback when unset.
func Bool(name string, fallback bool) (bool, error) {
	switch strings.ToLower(Setting(name)) {
	case "":
		return fallback, nil
	case "true", "1":
		return true, nil
	case "false", "0":
		return false, nil
	default:
		return false, invalid("%s must be true or false, got %q", name, Setting(name))
	}
}

// Port reads name as a TCP port and falls back to fallback when unset.
func Port(name string, fallback int) (int, error) {
	value := Setting(name)
	if value == "" {
		return fallback, nil
	}
	port, err := strconv.Atoi(value)
	if err != nil || port < 1 || port > 65535 {
		return 0, invalid("%s must be a port from 1 to 65535, got %q", name, value)
	}
	return port, nil
}

// IP reads name as an IPv4/IPv6 address and falls back to fallback when unset.
func IP(name, fallback string) (string, error) {
	value := Setting(name)
	if value == "" {
		return fallback, nil
	}
	address := net.ParseIP(value)
	if address == nil {
		return "", invalid("%s must be a valid IP address, got %q", name, value)
	}
	return address.String(), nil
}

// URL validates name as a URL with one of schemes. It returns "" when unset.
func URL(name string, schemes ...string) (string, error) {
	value := Setting(name)
	if value == "" {
		return "", nil
	}
	parsed, err := url.Parse(value)
	if err != nil || parsed.Scheme == "" || parsed.Host == "" {
		return "", invalid("%s is not a valid URL", name)
	}
	for _, scheme := range schemes {
		if parsed.Scheme == scheme {
			return value, nil
		}
	}
	return "", invalid("%s must use one of: %s", name, strings.Join(schemes, ", "))
}
