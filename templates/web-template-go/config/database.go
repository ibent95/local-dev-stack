package config

import (
	"fmt"
	"net/url"
	"strings"
)

// Database holds the optional connection URL. The template ships no driver
// bundle beyond the migration drivers; connect from bootstrap/ for your app.
type Database struct {
	URL string
}

// Target is the database/sql driver name and DSN for the URL.
type Target struct {
	Driver string
	DSN    string
}

// LoadDatabase reads the optional DATABASE_URL.
func LoadDatabase() (Database, error) {
	value := Setting("DATABASE_URL")
	if value == "" {
		return Database{}, nil
	}
	if strings.HasPrefix(value, "sqlite:") {
		if _, err := sqlitePath(value); err != nil {
			return Database{}, invalid("DATABASE_URL must use postgres, postgresql, mysql, mariadb, mongodb or sqlite")
		}
		return Database{URL: value}, nil
	}
	if _, err := URL("DATABASE_URL", "postgres", "postgresql", "mysql", "mariadb", "mongodb"); err != nil {
		return Database{}, err
	}
	return Database{URL: value}, nil
}

// Target resolves the database/sql driver and DSN. SQLite, PostgreSQL and
// MySQL/MariaDB are supported; MongoDB is rejected.
func (d Database) Target() (Target, error) {
	if d.URL == "" {
		return Target{}, fmt.Errorf("DATABASE_URL is required")
	}
	if strings.HasPrefix(d.URL, "sqlite:") {
		path, err := sqlitePath(d.URL)
		if err != nil {
			return Target{}, err
		}
		return Target{Driver: "sqlite", DSN: path}, nil
	}
	parsed, err := url.Parse(d.URL)
	if err != nil {
		return Target{}, invalid("DATABASE_URL is not a valid URL")
	}
	switch parsed.Scheme {
	case "postgres", "postgresql":
		return Target{Driver: "pgx", DSN: d.URL}, nil
	case "mysql", "mariadb":
		user := ""
		if parsed.User != nil {
			user = parsed.User.Username()
			if password, ok := parsed.User.Password(); ok {
				user += ":" + password
			}
		}
		host := parsed.Host
		if !strings.Contains(host, ":") {
			host += ":3306"
		}
		dsn := user + "@tcp(" + host + ")" + parsed.Path
		if parsed.RawQuery != "" {
			dsn += "?" + parsed.RawQuery
		}
		return Target{Driver: "mysql", DSN: dsn}, nil
	case "mongodb", "mongo":
		return Target{}, fmt.Errorf("SQL migrations are not supported for MongoDB")
	default:
		return Target{}, invalid("DATABASE_URL scheme %q is not supported by migrations", parsed.Scheme)
	}
}

func sqlitePath(value string) (string, error) {
	rest := strings.TrimPrefix(value, "sqlite://")
	if rest == value {
		rest = strings.TrimPrefix(value, "sqlite:")
	}
	if rest == "" {
		return "", fmt.Errorf("DATABASE_URL sqlite path must not be empty")
	}
	return rest, nil
}
