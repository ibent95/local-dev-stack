package main

import (
	"log"
	"os"

	"app/src/commands"
)

// Server-rendered web counterpart of svc-template-go (which returns JSON).
// Run `go run . migrate` once to apply migrations/*.sql.
func main() {
	if err := commands.Run(os.Args[1:]); err != nil {
		log.Fatal(err)
	}
}
