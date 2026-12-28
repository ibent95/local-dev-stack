package middlewares

import (
	"net/http"
	"time"

	"app/src/shared"
)

// RateLimit throttles write requests (POST/PUT/PATCH/DELETE) per client IP.
// Other methods pass through. Rejected writes return a 429 JSON envelope.
func RateLimit(limiter *shared.RateLimiter) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if shared.IsWriteMethod(r.Method) && !limiter.Allow(r, time.Now()) {
				shared.Utility().Warn("rate limit hit by " + limiter.ClientKey(r) + " on " + r.Method + " " + r.URL.Path)
				shared.Utility().Write(w, shared.Utility().Error("too many requests; try again later", http.StatusTooManyRequests))
				return
			}
			next.ServeHTTP(w, r)
		})
	}
}
