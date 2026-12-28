package shared

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"time"
)

const maxResponseBody = 4 << 20

// HTTP is a small JSON-friendly HTTP client.
type HTTP struct {
	client *http.Client
}

// NewHTTP builds a client with a request timeout.
func NewHTTP(timeout time.Duration) *HTTP {
	return &HTTP{client: &http.Client{Timeout: timeout}}
}

// Get sends a GET request and returns the response body.
func (h *HTTP) Get(ctx context.Context, url string, headers map[string]string) ([]byte, error) {
	return h.do(ctx, http.MethodGet, url, nil, headers)
}

// PostJSON sends a JSON body and returns the response body.
func (h *HTTP) PostJSON(ctx context.Context, url string, body any, headers map[string]string) ([]byte, error) {
	payload, err := json.Marshal(body)
	if err != nil {
		return nil, err
	}
	return h.do(ctx, http.MethodPost, url, payload, headers)
}

func (h *HTTP) do(ctx context.Context, method, url string, body []byte, headers map[string]string) ([]byte, error) {
	request, err := http.NewRequestWithContext(ctx, method, url, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	if body != nil {
		request.Header.Set("Content-Type", "application/json")
	}
	for key, value := range headers {
		request.Header.Set(key, value)
	}
	response, err := h.client.Do(request)
	if err != nil {
		return nil, err
	}
	defer response.Body.Close()
	data, err := io.ReadAll(io.LimitReader(response.Body, maxResponseBody))
	if err != nil {
		return nil, err
	}
	if response.StatusCode < 200 || response.StatusCode > 299 {
		return nil, fmt.Errorf("%s %s returned %d: %s", method, url, response.StatusCode, data)
	}
	return data, nil
}
