package shared

import (
	"log/slog"
	"os"
	"strings"
)

// Log writes leveled messages through slog.
type Log struct {
	logger *slog.Logger
}

// NewLog builds a logger for one of error, warn, info, debug or trace.
func NewLog(level string) *Log {
	var threshold slog.Level
	switch strings.ToLower(level) {
	case "error":
		threshold = slog.LevelError
	case "warn":
		threshold = slog.LevelWarn
	case "debug":
		threshold = slog.LevelDebug
	case "trace":
		threshold = slog.LevelDebug - 4
	default:
		threshold = slog.LevelInfo
	}
	return &Log{
		logger: slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{Level: threshold})),
	}
}

// Error writes an error message.
func (l *Log) Error(message string, args ...any) {
	l.logger.Error(message, args...)
}

// Warn writes a warning message.
func (l *Log) Warn(message string, args ...any) {
	l.logger.Warn(message, args...)
}

// Info writes an informational message.
func (l *Log) Info(message string, args ...any) {
	l.logger.Info(message, args...)
}

// Debug writes a debug message.
func (l *Log) Debug(message string, args ...any) {
	l.logger.Debug(message, args...)
}
