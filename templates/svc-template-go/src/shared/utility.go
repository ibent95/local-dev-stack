// Package shared holds the cross-cutting services every handler can use. It is
// the Go counterpart of the Laravel service boilerplate's `utility()` helper:
// one accessor for response envelopes, logging, common helpers and HTTP calls.
package shared

import (
	"context"
	"net/http"
	"time"
)

// Services is the single entry point to the shared services.
type Services struct {
	Common   Common
	Response Response
	Log      *Log
	HTTP     *HTTP
}

// NewServices builds the shared services for one log level.
func NewServices(logLevel string) *Services {
	return &Services{
		Response: Response{},
		Log:      NewLog(logLevel),
		HTTP:     NewHTTP(10 * time.Second),
	}
}

var current = NewServices("info")

// Utility returns the shared services configured at startup.
func Utility() *Services {
	return current
}

// Configure replaces the shared services. Call it once from bootstrap.
func Configure(services *Services) {
	current = services
}

// UUID returns a random version 4 UUID.
func (s *Services) UUID() (string, error) {
	return s.Common.UUID()
}

// RandomCode returns length random hexadecimal characters.
func (s *Services) RandomCode(length int) (string, error) {
	return s.Common.RandomCode(length)
}

// OK builds a 200 response envelope.
func (s *Services) OK(data any, message string) Envelope {
	return s.Response.OK(data, message)
}

// Created builds a 201 response envelope.
func (s *Services) Created(data any, message string) Envelope {
	return s.Response.Created(data, message)
}

// Error builds an error response envelope.
func (s *Services) Error(message string, status int) Envelope {
	return s.Response.Error(message, status)
}

// Write sends an envelope as JSON.
func (s *Services) Write(w http.ResponseWriter, envelope Envelope) {
	s.Response.Write(w, envelope)
}

// LogError logs an error message.
func (s *Services) LogError(message string, args ...any) {
	s.Log.Error(message, args...)
}

// Warn logs a warning message.
func (s *Services) Warn(message string, args ...any) {
	s.Log.Warn(message, args...)
}

// Info logs an informational message.
func (s *Services) Info(message string, args ...any) {
	s.Log.Info(message, args...)
}

// Debug logs a debug message.
func (s *Services) Debug(message string, args ...any) {
	s.Log.Debug(message, args...)
}

// Get sends a GET request through the shared HTTP client.
func (s *Services) Get(ctx context.Context, url string, headers map[string]string) ([]byte, error) {
	return s.HTTP.Get(ctx, url, headers)
}

// PostJSON sends a JSON body through the shared HTTP client.
func (s *Services) PostJSON(ctx context.Context, url string, body any, headers map[string]string) ([]byte, error) {
	return s.HTTP.PostJSON(ctx, url, body, headers)
}
