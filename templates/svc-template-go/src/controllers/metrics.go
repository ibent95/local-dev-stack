package controllers

import (
	"net/http"

	"app/src/shared"
)

// Metrics returns the Prometheus text exposition of the HTTP counters.
func Metrics(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/plain; version=0.0.4; charset=utf-8")
	_, _ = w.Write([]byte(shared.RenderMetrics()))
}
