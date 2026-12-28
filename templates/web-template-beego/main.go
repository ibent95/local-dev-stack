package main

import (
	"app/routers"

	"github.com/beego/beego/v2/server/web"
)

// Server-rendered web template built with Beego (Go framework).
func main() {
	routers.Init()
	web.Run()
}
