package shared

import (
	"sort"
	"strings"
	"sync"
	"sync/atomic"
)

var (
	httpInFlight atomic.Int64
	httpRequests = struct {
		sync.Mutex
		counts map[[2]string]uint64
	}{counts: make(map[[2]string]uint64)}
)

// HTTPRequestStarted counts one request entering the metrics middleware.
func HTTPRequestStarted() {
	httpInFlight.Add(1)
}

// HTTPRequestFinished counts one completed request by method and status code.
func HTTPRequestFinished(method, status string) {
	for {
		current := httpInFlight.Load()
		next := current - 1
		if next < 0 {
			next = 0
		}
		if httpInFlight.CompareAndSwap(current, next) {
			break
		}
	}
	httpRequests.Lock()
	httpRequests.counts[[2]string{method, status}]++
	httpRequests.Unlock()
}

// RenderMetrics returns the counters in Prometheus text format (0.0.4).
func RenderMetrics() string {
	var out strings.Builder
	out.WriteString("# HELP app_http_in_flight HTTP requests currently being handled.\n")
	out.WriteString("# TYPE app_http_in_flight gauge\n")
	out.WriteString("app_http_in_flight ")
	out.WriteString(itoa64(httpInFlight.Load()))
	out.WriteString("\n")
	out.WriteString("# HELP app_http_requests_total HTTP requests handled.\n")
	out.WriteString("# TYPE app_http_requests_total counter\n")
	httpRequests.Lock()
	keys := make([][2]string, 0, len(httpRequests.counts))
	for key := range httpRequests.counts {
		keys = append(keys, key)
	}
	sort.Slice(keys, func(i, j int) bool {
		if keys[i][0] != keys[j][0] {
			return keys[i][0] < keys[j][0]
		}
		return keys[i][1] < keys[j][1]
	})
	for _, key := range keys {
		out.WriteString(`app_http_requests_total{method="`)
		out.WriteString(key[0])
		out.WriteString(`",status="`)
		out.WriteString(key[1])
		out.WriteString(`"} `)
		out.WriteString(itoa64(int64(httpRequests.counts[key])))
		out.WriteString("\n")
	}
	httpRequests.Unlock()
	return out.String()
}

func itoa64(value int64) string {
	if value == 0 {
		return "0"
	}
	negative := value < 0
	if negative {
		value = -value
	}
	var digits []byte
	for value > 0 {
		digits = append([]byte{byte('0' + value%10)}, digits...)
		value /= 10
	}
	if negative {
		return "-" + string(digits)
	}
	return string(digits)
}
