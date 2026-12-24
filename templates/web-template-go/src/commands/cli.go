package commands

import "fmt"

// Run dispatches the CLI: `serve` (default) or `migrate`.
func Run(args []string) error {
	if len(args) == 0 {
		return Serve()
	}
	switch args[0] {
	case "serve":
		return Serve()
	case "migrate":
		return Migrate()
	default:
		return fmt.Errorf("unknown command %q (use serve or migrate)", args[0])
	}
}
