package shared

import (
	"strings"
	"testing"
)

func TestRenderMetrics(t *testing.T) {
	HTTPRequestStarted()
	HTTPRequestFinished("GET", "200")
	text := RenderMetrics()
	if !strings.Contains(text, "# TYPE app_http_in_flight gauge") {
		t.Fatalf("missing in-flight type: %s", text)
	}
	if !strings.Contains(text, "# TYPE app_http_requests_total counter") {
		t.Fatalf("missing counter type: %s", text)
	}
	if !strings.Contains(text, `app_http_requests_total{method="GET",status="200"}`) {
		t.Fatalf("missing counted request: %s", text)
	}
}
