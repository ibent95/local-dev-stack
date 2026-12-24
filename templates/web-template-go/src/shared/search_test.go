package shared

import (
	"context"
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"
	"testing"

	"app/config"
)

func TestSearchClientCallsMeilisearchAPI(t *testing.T) {
	var mu sync.Mutex
	var requests []string
	replies := []struct {
		status int
		body   string
	}{
		{http.StatusConflict, `{"code":"index_already_exists"}`},
		{http.StatusAccepted, `{"taskUid":0}`},
		{http.StatusOK, `{"hits":[{"id":"1","title":"Hello"}]}`},
		{http.StatusAccepted, `{"taskUid":1}`},
	}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		mu.Lock()
		requests = append(requests, r.Method+" "+r.URL.Path+" "+string(body)+" "+r.Header.Get("Authorization"))
		index := len(requests) - 1
		mu.Unlock()
		w.Header().Set("Content-Type", "application/json")
		reply := replies[index]
		w.WriteHeader(reply.status)
		_, _ = w.Write([]byte(reply.body))
	}))
	defer server.Close()

	client := NewSearch(config.Search{URL: server.URL, MasterKey: "test-key", Index: "app"})
	ctx := context.Background()
	if err := client.EnsureIndex(ctx); err != nil {
		t.Fatalf("EnsureIndex: %v", err)
	}
	if err := client.IndexDocument(ctx, map[string]string{"id": "1", "title": "Hello"}); err != nil {
		t.Fatalf("IndexDocument: %v", err)
	}
	hits, err := Search[map[string]any](ctx, client, "hello", 5)
	if err != nil {
		t.Fatalf("Search: %v", err)
	}
	if len(hits) != 1 || hits[0]["id"] != "1" || hits[0]["title"] != "Hello" {
		t.Fatalf("unexpected hits: %#v", hits)
	}
	if err := client.DeleteDocument(ctx, "1"); err != nil {
		t.Fatalf("DeleteDocument: %v", err)
	}

	mu.Lock()
	defer mu.Unlock()
	if len(requests) != 4 {
		t.Fatalf("expected 4 requests, got %d", len(requests))
	}
	expected := []string{
		"POST /indexes ",
		"PUT /indexes/app/documents ",
		"POST /indexes/app/search ",
		"DELETE /indexes/app/documents/1 ",
	}
	for index, prefix := range expected {
		if !strings.HasPrefix(requests[index], prefix) {
			t.Fatalf("request %d did not start with %q: %s", index, prefix, requests[index])
		}
		if !strings.Contains(requests[index], "Bearer test-key") {
			t.Fatalf("request %d without bearer key: %s", index, requests[index])
		}
	}
	if !strings.Contains(requests[0], `"primaryKey":"id"`) {
		t.Fatalf("index body missing primaryKey: %s", requests[0])
	}
	if !strings.Contains(requests[2], `"q":"hello"`) {
		t.Fatalf("search body missing q: %s", requests[2])
	}
}

func TestSearchErrors(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusInternalServerError)
		_, _ = w.Write([]byte(`{"message":"boom"}`))
	}))
	client := NewSearch(config.Search{URL: server.URL, MasterKey: "key", Index: "app"})
	if err := client.EnsureIndex(context.Background()); !errors.Is(err, ErrSearchRejected) {
		t.Fatalf("expected rejected, got %v", err)
	}
	server.Close()
	if err := client.EnsureIndex(context.Background()); !errors.Is(err, ErrSearchUnavailable) {
		t.Fatalf("expected unavailable, got %v", err)
	}
}
