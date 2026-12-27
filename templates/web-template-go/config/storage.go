package config

import (
	"net/url"
	"strings"
)

// Storage describes the local or S3-compatible storage backend.
type Storage struct {
	Driver    string
	Root      string
	Bucket    string
	Region    string
	Endpoint  string
	AccessKey string
	SecretKey string
	Token     string
}

// LoadStorage reads STORAGE_* and AWS_*. Local storage at data/storage is the
// default.
func LoadStorage() (Storage, error) {
	driver := Setting("STORAGE_DRIVER")
	legacy := Setting("STORAGE_DISK")
	if driver == "" && legacy != "" {
		return Storage{}, invalid("STORAGE_DISK was renamed; set STORAGE_DRIVER to its previous value")
	}
	if driver != "" && legacy != "" && !strings.EqualFold(driver, legacy) {
		return Storage{}, invalid("STORAGE_DRIVER and legacy STORAGE_DISK disagree; remove STORAGE_DISK")
	}
	if driver == "" {
		driver = "local"
	}
	switch strings.ToLower(driver) {
	case "local":
		root := Setting("STORAGE_ROOT")
		if root == "" {
			root = "data/storage"
		}
		return Storage{Driver: "local", Root: root}, nil
	case "s3":
		bucket := Setting("AWS_BUCKET")
		if bucket == "" {
			return Storage{}, invalid("AWS_BUCKET is required for S3 storage")
		}
		accessKey := Setting("AWS_ACCESS_KEY_ID")
		if accessKey == "" {
			return Storage{}, invalid("AWS_ACCESS_KEY_ID is required for S3 storage")
		}
		secretKey := Setting("AWS_SECRET_ACCESS_KEY")
		if secretKey == "" {
			return Storage{}, invalid("AWS_SECRET_ACCESS_KEY is required for S3 storage")
		}
		region := Setting("AWS_DEFAULT_REGION")
		if region == "" {
			region = "us-east-1"
		}
		endpoint := Setting("AWS_ENDPOINT_URL")
		if endpoint != "" {
			if err := validateHTTPSEndpoint(endpoint); err != nil {
				return Storage{}, err
			}
		}
		return Storage{
			Driver:    "s3",
			Bucket:    bucket,
			Region:    region,
			Endpoint:  endpoint,
			AccessKey: accessKey,
			SecretKey: secretKey,
			Token:     Setting("AWS_SESSION_TOKEN"),
		}, nil
	default:
		return Storage{}, invalid("STORAGE_DRIVER must be local or s3")
	}
}

func validateHTTPSEndpoint(endpoint string) error {
	parsed, err := url.Parse(endpoint)
	if err != nil || (parsed.Scheme != "http" && parsed.Scheme != "https") || parsed.Host == "" ||
		parsed.User != nil || parsed.RawQuery != "" || parsed.Fragment != "" {
		return invalid("AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment")
	}
	return nil
}
