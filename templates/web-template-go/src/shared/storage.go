package shared

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"

	"github.com/aws/aws-sdk-go-v2/aws"
	awsconfig "github.com/aws/aws-sdk-go-v2/config"
	"github.com/aws/aws-sdk-go-v2/credentials"
	"github.com/aws/aws-sdk-go-v2/service/s3"

	"app/config"
)

// ErrInvalidStorageKey reports a key that is not a safe relative object name.
var ErrInvalidStorageKey = errors.New("invalid storage key")

// Storage gives the same object API for local files and S3-compatible storage.
type Storage struct {
	localRoot string
	client    *s3.Client
	bucket    string
}

// NewLocalStorage prepares local storage under root.
func NewLocalStorage(root string) (*Storage, error) {
	if root == "" {
		root = "data/storage"
	}
	if err := os.MkdirAll(root, 0o755); err != nil {
		return nil, fmt.Errorf("storage directory: %w", err)
	}
	return &Storage{localRoot: root}, nil
}

// NewS3Storage builds an S3 client with explicit credentials. S3-compatible
// endpoints use path-style requests.
func NewS3Storage(cfg config.Storage) (*Storage, error) {
	awsCfg, err := awsconfig.LoadDefaultConfig(context.Background(),
		awsconfig.WithRegion(cfg.Region),
		awsconfig.WithCredentialsProvider(credentials.NewStaticCredentialsProvider(cfg.AccessKey, cfg.SecretKey, cfg.Token)),
	)
	if err != nil {
		return nil, fmt.Errorf("S3 configuration: %w", err)
	}
	client := s3.NewFromConfig(awsCfg, func(options *s3.Options) {
		if cfg.Endpoint != "" {
			options.BaseEndpoint = aws.String(cfg.Endpoint)
			options.UsePathStyle = true
		}
	})
	return &Storage{client: client, bucket: cfg.Bucket}, nil
}

// Put writes or overwrites an object.
func (s *Storage) Put(key string, value []byte) error {
	if err := validateStorageKey(key); err != nil {
		return err
	}
	if s.client == nil {
		path := filepath.Join(s.localRoot, filepath.FromSlash(key))
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			return err
		}
		return os.WriteFile(path, value, 0o644)
	}
	_, err := s.client.PutObject(context.Background(), &s3.PutObjectInput{
		Bucket: aws.String(s.bucket),
		Key:    aws.String(key),
		Body:   bytes.NewReader(value),
	})
	if err != nil {
		return fmt.Errorf("storage put %s: %w", key, err)
	}
	return nil
}

// Get reads an object.
func (s *Storage) Get(key string) ([]byte, error) {
	if err := validateStorageKey(key); err != nil {
		return nil, err
	}
	if s.client == nil {
		return os.ReadFile(filepath.Join(s.localRoot, filepath.FromSlash(key)))
	}
	output, err := s.client.GetObject(context.Background(), &s3.GetObjectInput{
		Bucket: aws.String(s.bucket),
		Key:    aws.String(key),
	})
	if err != nil {
		return nil, fmt.Errorf("storage get %s: %w", key, err)
	}
	defer output.Body.Close()
	data, err := io.ReadAll(output.Body)
	if err != nil {
		return nil, fmt.Errorf("storage get %s: %w", key, err)
	}
	return data, nil
}

// Delete removes an object. Deleting a missing object succeeds.
func (s *Storage) Delete(key string) error {
	if err := validateStorageKey(key); err != nil {
		return err
	}
	if s.client == nil {
		err := os.Remove(filepath.Join(s.localRoot, filepath.FromSlash(key)))
		if err != nil && !os.IsNotExist(err) {
			return err
		}
		return nil
	}
	_, err := s.client.DeleteObject(context.Background(), &s3.DeleteObjectInput{
		Bucket: aws.String(s.bucket),
		Key:    aws.String(key),
	})
	if err != nil {
		return fmt.Errorf("storage delete %s: %w", key, err)
	}
	return nil
}

func validateStorageKey(key string) error {
	if key == "" || strings.ContainsAny(key, "\\:") {
		return ErrInvalidStorageKey
	}
	for _, char := range key {
		if char < 0x20 || char == 0x7f {
			return ErrInvalidStorageKey
		}
	}
	for _, part := range strings.Split(key, "/") {
		if part == "" || part == "." || part == ".." {
			return ErrInvalidStorageKey
		}
	}
	return nil
}
