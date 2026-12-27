package shared

import (
	"net"
	"net/http"
	"strings"
	"sync"
	"time"
)

const maxRateLimitKeys = 10_000

type rateWindow struct {
	started time.Time
	count   int
}

// RateLimiter is an in-memory fixed-window throttle for write requests.
type RateLimiter struct {
	mu          sync.Mutex
	limit       int
	window      time.Duration
	trustedHops int
	hits        map[string]rateWindow
}

// NewRateLimiter allows limit writes per client IP per window. trustedHops is
// the number of reverse proxies whose X-Forwarded-For entries are trusted.
func NewRateLimiter(limit int, window time.Duration, trustedHops int) *RateLimiter {
	if limit < 1 {
		limit = 1
	}
	if window < time.Second {
		window = time.Second
	}
	return &RateLimiter{
		limit:       limit,
		window:      window,
		trustedHops: trustedHops,
		hits:        make(map[string]rateWindow),
	}
}

// Allow counts one request for r. It returns false when the window is full.
func (l *RateLimiter) Allow(r *http.Request, now time.Time) bool {
	key := ClientIP(r, l.trustedHops)
	l.mu.Lock()
	defer l.mu.Unlock()
	if len(l.hits) >= maxRateLimitKeys {
		for existing, entry := range l.hits {
			if now.Sub(entry.started) >= l.window {
				delete(l.hits, existing)
			}
		}
	}
	entry := l.hits[key]
	if entry.started.IsZero() || now.Sub(entry.started) >= l.window {
		entry = rateWindow{started: now}
	}
	if entry.count >= l.limit {
		l.hits[key] = entry
		return false
	}
	entry.count++
	l.hits[key] = entry
	return true
}

// ClientKey returns the limiter key for r using the configured trusted hops.
func (l *RateLimiter) ClientKey(r *http.Request) string {
	return ClientIP(r, l.trustedHops)
}

// IsWriteMethod reports whether the method is throttled.
func IsWriteMethod(method string) bool {
	return method == http.MethodPost || method == http.MethodPut ||
		method == http.MethodPatch || method == http.MethodDelete
}

// ClientIP resolves the limiter key from X-Forwarded-For and the peer address.
func ClientIP(r *http.Request, trustedHops int) string {
	peer := r.RemoteAddr
	if host, _, err := net.SplitHostPort(peer); err == nil {
		peer = host
	}
	peerIP := parseIP(peer)
	fallback := func() string {
		if peerIP != "" {
			return peerIP
		}
		return "unknown"
	}
	if trustedHops == 0 {
		return fallback()
	}
	var chain []string
	for _, header := range r.Header.Values("X-Forwarded-For") {
		for _, part := range strings.Split(header, ",") {
			if trimmed := strings.TrimSpace(part); trimmed != "" {
				chain = append(chain, trimmed)
			}
		}
	}
	if peer != "" {
		chain = append(chain, peer)
	}
	index := len(chain) - 1 - trustedHops
	if index < 0 || index >= len(chain) {
		return fallback()
	}
	if ip := parseIP(chain[index]); ip != "" {
		return ip
	}
	return fallback()
}

func parseIP(value string) string {
	trimmed := strings.TrimSpace(value)
	ip := net.ParseIP(trimmed)
	if ip == nil {
		return ""
	}
	return ip.String()
}
