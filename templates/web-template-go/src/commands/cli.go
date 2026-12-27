package commands

import "fmt"

// Run dispatches the CLI: serve (default), migrate or make.
func Run(args []string) error {
	if len(args) == 0 {
		return Serve()
	}
	switch args[0] {
	case "serve":
		return Serve()
	case "migrate":
		return Migrate()
	case "make":
		return Make(args[1:])
	default:
		return fmt.Errorf("unknown command %q (use serve, migrate or make)", args[0])
	}
}
