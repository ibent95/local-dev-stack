package config

import (
	"net/url"
	"strings"
)

// Search holds the optional Meilisearch settings.
type Search struct {
	URL       string
	MasterKey string
	Index     string
}

// LoadSearch reads MEILISEARCH_*. It returns nil when search is not
// configured. MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together;
// MEILISEARCH_INDEX defaults to "documents".
func LoadSearch() (*Search, error) {
	rawURL := Setting("MEILISEARCH_URL")
	key := Setting("MEILISEARCH_MASTER_KEY")
	index := Setting("MEILISEARCH_INDEX")
	if rawURL == "" && key == "" {
		if index != "" {
			return nil, invalid("MEILISEARCH_INDEX requires MEILISEARCH_URL and MEILISEARCH_MASTER_KEY")
		}
		return nil, nil
	}
	if rawURL == "" || key == "" {
		return nil, invalid("MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together")
	}
	validURL, err := validateSearchURL(rawURL)
	if err != nil {
		return nil, err
	}
	if index == "" {
		index = "documents"
	}
	if !validSearchIndex(index) {
		return nil, invalid("MEILISEARCH_INDEX must use 1-64 ASCII letters, digits, hyphens, or underscores")
	}
	return &Search{URL: validURL, MasterKey: key, Index: index}, nil
}

func validateSearchURL(value string) (string, error) {
	if strings.ContainsAny(value, " \t\r\n") {
		return "", invalid("MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment")
	}
	parsed, err := url.Parse(value)
	if err != nil || (parsed.Scheme != "http" && parsed.Scheme != "https") ||
		parsed.Host == "" || parsed.User != nil || parsed.RawQuery != "" || parsed.Fragment != "" {
		return "", invalid("MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment")
	}
	return strings.TrimRight(value, "/"), nil
}

func validSearchIndex(index string) bool {
	if len(index) < 1 || len(index) > 64 {
		return false
	}
	for _, char := range index {
		letter := (char >= 'a' && char <= 'z') || (char >= 'A' && char <= 'Z') ||
			(char >= '0' && char <= '9') || char == '-' || char == '_'
		if !letter {
			return false
		}
	}
	return true
}
