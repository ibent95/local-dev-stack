package main

import (
	"log"

	"app/actions"
)

// Server-rendered web template built with Buffalo (Go framework).
func main() {
	if err := actions.App().Serve(); err != nil {
		log.Fatal(err)
	}
}
