package config

import "testing"

func TestLoadSearchDefaultsAndValidation(t *testing.T) {
	t.Setenv("MEILISEARCH_URL", "")
	t.Setenv("MEILISEARCH_MASTER_KEY", "")
	t.Setenv("MEILISEARCH_INDEX", "")
	search, err := LoadSearch()
	if err != nil || search != nil {
		t.Fatalf("unset should disable search: %+v %v", search, err)
	}

	t.Setenv("MEILISEARCH_INDEX", "documents")
	if _, err := LoadSearch(); err == nil {
		t.Fatal("index without URL and key should fail")
	}

	t.Setenv("MEILISEARCH_URL", "http://meilisearch:7700/")
	t.Setenv("MEILISEARCH_MASTER_KEY", "key")
	t.Setenv("MEILISEARCH_INDEX", "")
	search, err = LoadSearch()
	if err != nil {
		t.Fatalf("valid settings rejected: %v", err)
	}
	if search.URL != "http://meilisearch:7700" || search.Index != "documents" || search.MasterKey != "key" {
		t.Fatalf("unexpected search config: %+v", search)
	}

	for _, bad := range []string{
		"ftp://meilisearch:7700",
		"http://user:pass@meilisearch:7700",
		"http://meilisearch:7700?x=1",
		"http://meilisearch:7700#frag",
	} {
		t.Setenv("MEILISEARCH_URL", bad)
		if _, err := LoadSearch(); err == nil {
			t.Fatalf("expected %q to fail", bad)
		}
	}

	t.Setenv("MEILISEARCH_URL", "http://meilisearch:7700")
	t.Setenv("MEILISEARCH_MASTER_KEY", "")
	if _, err := LoadSearch(); err == nil {
		t.Fatal("URL without key should fail")
	}

	t.Setenv("MEILISEARCH_MASTER_KEY", "key")
	t.Setenv("MEILISEARCH_INDEX", "bad index")
	if _, err := LoadSearch(); err == nil {
		t.Fatal("invalid index should fail")
	}
}
