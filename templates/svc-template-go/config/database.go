package config

// Database holds the optional connection URL. The template ships no driver,
// so this module only validates the value; connect from bootstrap/.
type Database struct {
	URL string
}

// LoadDatabase reads the optional DATABASE_URL.
func LoadDatabase() (Database, error) {
	value, err := URL("DATABASE_URL", "postgres", "postgresql", "mysql", "mariadb", "mongodb")
	if err != nil {
		return Database{}, err
	}
	return Database{URL: value}, nil
}
