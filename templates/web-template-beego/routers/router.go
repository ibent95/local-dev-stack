package routers

import (
	"app/controllers"

	"github.com/beego/beego/v2/server/web"
)

// Init registers the static path and routes.
func Init() {
	web.SetStaticPath("/static", "static")
	web.Router("/", &controllers.MainController{})
	web.Router("/health", &controllers.HealthController{})
}
