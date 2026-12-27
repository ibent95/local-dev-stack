package actions

import (
	"net/http"
	"os"

	"github.com/gobuffalo/buffalo"
)

// HomeHandler renders templates/index.plush.html.
func HomeHandler(c buffalo.Context) error {
	host, err := os.Hostname()
	if err != nil {
		host = "unknown"
	}
	c.Set("host", host)
	return c.Render(http.StatusOK, r.HTML("index.plush.html"))
}

// HealthHandler answers 200 while the process is up.
func HealthHandler(c buffalo.Context) error {
	return c.Render(http.StatusOK, r.String("ok"))
}
