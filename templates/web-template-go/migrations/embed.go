// Package migrations embeds the SQL files in this directory and applies them
// once each, in filename order.
package migrations

import "embed"

// Files holds every file in the migrations directory.
//
//go:embed *
var Files embed.FS
