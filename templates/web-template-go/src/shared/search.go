package shared

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"strings"
	"time"

	"app/config"
)

// Search errors mirror the Rust template's SearchError variants.
var (
	ErrSearchUnavailable = errors.New("search service is unavailable")
	ErrSearchRejected    = errors.New("search service rejected the request")
	ErrSearchInvalid     = errors.New("search service returned an invalid response")
)

const maxSearchResponse = 4 << 20

// SearchService is the optional Meilisearch client. The index is created on
// startup with `id` as primary key, so every document's id is a string.
type SearchService struct {
	base  string
	key   string
	index string
	http  *http.Client
}

// NewSearch builds a Meilisearch client with a five second timeout.
func NewSearch(cfg config.Search) *SearchService {
	return &SearchService{
		base:  strings.TrimRight(cfg.URL, "/"),
		key:   cfg.MasterKey,
		index: cfg.Index,
		http: &http.Client{
			Timeout:   5 * time.Second,
			Transport: &http.Transport{Proxy: nil},
		},
	}
}

// Index returns the index name this client reads and writes.
func (s *SearchService) Index() string {
	return s.index
}

// EnsureIndex creates the index when missing (primary key `id`). An existing
// index is left untouched, so startup is idempotent.
func (s *SearchService) EnsureIndex(ctx context.Context) error {
	status, body, err := s.do(ctx, http.MethodPost, "/indexes", map[string]string{
		"uid": s.index, "primaryKey": "id",
	})
	if err != nil {
		return err
	}
	if status < 200 || status > 299 {
		if strings.Contains(string(body), "index_already_exists") {
			return nil
		}
		Utility().LogError("Meilisearch create index failed: %s", body)
		return ErrSearchRejected
	}
	return nil
}

// IndexDocument inserts or replaces a document. The document must carry an
// `id` field.
func (s *SearchService) IndexDocument(ctx context.Context, document any) error {
	status, _, err := s.do(ctx, http.MethodPut, "/indexes/"+s.index+"/documents", document)
	if err != nil {
		return err
	}
	if status < 200 || status > 299 {
		Utility().LogError("Meilisearch index document failed: %d", status)
		return ErrSearchRejected
	}
	return nil
}

// DeleteDocument removes one document by its primary key.
func (s *SearchService) DeleteDocument(ctx context.Context, id string) error {
	status, _, err := s.do(ctx, http.MethodDelete, "/indexes/"+s.index+"/documents/"+url.PathEscape(id), nil)
	if err != nil {
		return err
	}
	if status < 200 || status > 299 {
		Utility().LogError("Meilisearch delete document failed: %d", status)
		return ErrSearchRejected
	}
	return nil
}

// Search queries the index and returns the hits decoded as T. Go methods
// cannot take type parameters, so this is a package function:
// shared.Search[Document](ctx, client, "hello", 10).
func Search[T any](ctx context.Context, s *SearchService, query string, limit int) ([]T, error) {
	status, body, err := s.do(ctx, http.MethodPost, "/indexes/"+s.index+"/search", map[string]any{
		"q": query, "limit": limit,
	})
	if err != nil {
		return nil, err
	}
	if status < 200 || status > 299 {
		Utility().LogError("Meilisearch search failed: %d", status)
		return nil, ErrSearchRejected
	}
	var response struct {
		Hits []T `json:"hits"`
	}
	if err := json.Unmarshal(body, &response); err != nil {
		return nil, ErrSearchInvalid
	}
	return response.Hits, nil
}

func (s *SearchService) do(ctx context.Context, method, path string, payload any) (int, []byte, error) {
	var reader io.Reader
	if payload != nil {
		data, err := json.Marshal(payload)
		if err != nil {
			return 0, nil, err
		}
		reader = bytes.NewReader(data)
	}
	request, err := http.NewRequestWithContext(ctx, method, s.base+path, reader)
	if err != nil {
		return 0, nil, ErrSearchUnavailable
	}
	if payload != nil {
		request.Header.Set("Content-Type", "application/json")
	}
	request.Header.Set("Authorization", "Bearer "+s.key)
	response, err := s.http.Do(request)
	if err != nil {
		return 0, nil, ErrSearchUnavailable
	}
	defer response.Body.Close()
	body, err := io.ReadAll(io.LimitReader(response.Body, maxSearchResponse))
	if err != nil {
		return 0, nil, ErrSearchUnavailable
	}
	return response.StatusCode, body, nil
}
