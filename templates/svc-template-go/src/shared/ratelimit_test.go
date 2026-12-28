package shared

import (
	"net/http"
	"net/http/httptest"
	"testing"
	"time"
)

func TestRateLimiterWindowAndClients(t *testing.T) {
	limiter := NewRateLimiter(2, time.Minute, 0)
	request := httptest.NewRequest(http.MethodPost, "/", nil)
	request.RemoteAddr = "1.2.3.4:1234"
	start := time.Now()
	if !limiter.Allow(request, start) || !limiter.Allow(request, start.Add(time.Second)) {
		t.Fatal("first two writes should pass")
	}
	if limiter.Allow(request, start.Add(2*time.Second)) {
		t.Fatal("third write should be limited")
	}
	other := httptest.NewRequest(http.MethodPost, "/", nil)
	other.RemoteAddr = "5.6.7.8:1234"
	if !limiter.Allow(other, start.Add(2*time.Second)) {
		t.Fatal("another client has its own window")
	}
	if !limiter.Allow(request, start.Add(61*time.Second)) {
		t.Fatal("window should reset after a minute")
	}
}

func TestClientIPUsesTrustedForwardedHops(t *testing.T) {
	request := httptest.NewRequest(http.MethodPost, "/", nil)
	request.RemoteAddr = "127.0.0.1:1234"
	request.Header.Set("X-Forwarded-For", "1.1.1.1, 203.0.113.7")
	if got := ClientIP(request, 0); got != "127.0.0.1" {
		t.Fatalf("without trusted hops the header is ignored, got %q", got)
	}
	if got := ClientIP(request, 1); got != "203.0.113.7" {
		t.Fatalf("one trusted hop should read the entry nginx appended, got %q", got)
	}
	request.Header.Set("X-Forwarded-For", "not-an-ip")
	if got := ClientIP(request, 1); got != "127.0.0.1" {
		t.Fatalf("invalid entry should fall back to peer, got %q", got)
	}
}

func TestIsWriteMethod(t *testing.T) {
	for _, method := range []string{http.MethodPost, http.MethodPut, http.MethodPatch, http.MethodDelete} {
		if !IsWriteMethod(method) {
			t.Fatalf("%s should be throttled", method)
		}
	}
	if IsWriteMethod(http.MethodGet) || IsWriteMethod(http.MethodHead) {
		t.Fatal("read methods should pass through")
	}
}
