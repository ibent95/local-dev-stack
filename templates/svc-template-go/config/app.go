package config

import (
	"net"
	"strconv"
	"strings"
)

// Log levels accepted by LOG_LEVEL.
const (
	LogError = "error"
	LogWarn  = "warn"
	LogInfo  = "info"
	LogDebug = "debug"
	LogTrace = "trace"
)

// App holds the validated HTTP listener settings.
type App struct {
	BindAddr string
	Port     int
	LogLevel string
}

// Address is the host:port string the server binds.
func (a App) Address() string {
	return net.JoinHostPort(a.BindAddr, strconv.Itoa(a.Port))
}

// LoadApp reads BIND_ADDR, PORT and LOG_LEVEL.
func LoadApp() (App, error) {
	bindAddr, err := IP("BIND_ADDR", "0.0.0.0")
	if err != nil {
		return App{}, err
	}
	port, err := Port("PORT", 8080)
	if err != nil {
		return App{}, err
	}
	level := strings.ToLower(Setting("LOG_LEVEL"))
	if level == "" {
		level = LogInfo
	}
	switch level {
	case LogError, LogWarn, LogInfo, LogDebug, LogTrace:
	default:
		return App{}, invalid("LOG_LEVEL must be error, warn, info, debug, or trace, got %q", level)
	}
	return App{BindAddr: bindAddr, Port: port, LogLevel: level}, nil
}
