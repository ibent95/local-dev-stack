package controllers

import "net/http"

// Health is the liveness probe used by the stack healthchecks.
func Health(w http.ResponseWriter, r *http.Request) {
	w.Write([]byte("ok"))
}
