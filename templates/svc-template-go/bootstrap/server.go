package bootstrap

import (
	"net/http"

	"app/config"
	"app/src/shared"
)

// Serve configures the shared services, binds the validated address and serves
// the routes.
func Serve(app config.App, search *shared.SearchService, throttle config.RateLimit) error {
	shared.Configure(shared.NewServices(app.LogLevel))
	shared.Utility().Info("listening on " + app.Address() + " (log level " + app.LogLevel + ")")
	shared.Utility().Info("Meilisearch: " + enabled(search != nil))
	shared.Utility().Info("write rate limit: " + itoa(throttle.Requests) + " requests per " + itoa(int(throttle.Window.Seconds())) + "s (trusted hops: " + itoa(throttle.TrustedHops) + ")")
	return http.ListenAndServe(app.Address(), Routes(app, search, throttle))
}

func enabled(value bool) string {
	if value {
		return "enabled"
	}
	return "disabled"
}

func itoa(value int) string {
	if value == 0 {
		return "0"
	}
	negative := value < 0
	if negative {
		value = -value
	}
	var digits []byte
	for value > 0 {
		digits = append([]byte{byte('0' + value%10)}, digits...)
		value /= 10
	}
	if negative {
		return "-" + string(digits)
	}
	return string(digits)
}
