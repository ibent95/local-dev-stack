package controllers

import (
	"os"

	"github.com/beego/beego/v2/server/web"
)

// MainController renders views/index.tpl.
type MainController struct {
	web.Controller
}

// Get answers GET /.
func (c *MainController) Get() {
	host, err := os.Hostname()
	if err != nil {
		host = "unknown"
	}
	c.Data["Host"] = host
	c.TplName = "index.tpl"
}

// HealthController answers GET /health.
type HealthController struct {
	web.Controller
}

// Get answers 200 while the process is up.
func (c *HealthController) Get() {
	c.Ctx.WriteString("ok")
}
