package main

import (
	"log"

	"app/src/commands"
)

func main() {
	if err := commands.Serve(); err != nil {
		log.Fatal(err)
	}
}
