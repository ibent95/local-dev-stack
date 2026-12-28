package actions

import (
	"net/http"
	"os"

	"github.com/gobuffalo/buffalo"
	"github.com/gobuffalo/buffalo/render"
)

var r *render.Engine

// App builds the Buffalo application with its renderer and routes.
func App() *buffalo.App {
	if r == nil {
		r = render.New(render.Options{
			TemplatesFS: os.DirFS("templates"),
		})
	}

	addr := os.Getenv("APP_ADDR")
	if addr == "" {
		addr = "0.0.0.0:8080"
	}

	app := buffalo.New(buffalo.Options{
		Name:      "web-template-buffalo",
		Addr:      addr,
		Env:       env("APP_ENV", "development"),
		WorkerOff: true,
	})

	app.GET("/health", HealthHandler)
	app.GET("/", HomeHandler)
	app.ServeFiles("/static", http.Dir("static"))

	return app
}

func env(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}
