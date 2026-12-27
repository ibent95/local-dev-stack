package shared

import (
	"crypto/tls"
	"fmt"
	"net"
	"net/url"
	"strings"
	"time"

	"github.com/go-ldap/ldap/v3"

	"app/config"
)

// Ldap opens a fresh, optionally service-bound connection for each operation.
type Ldap struct {
	url      string
	starttls bool
	timeout  time.Duration
	bind     *config.LdapBind
}

// NewLdap builds an LDAP client from validated settings.
func NewLdap(cfg config.Ldap) *Ldap {
	return &Ldap{url: cfg.URL, starttls: cfg.StartTLS, timeout: cfg.Timeout, bind: cfg.Bind}
}

// Timeout is the configured connection, bind and TLS timeout.
func (l *Ldap) Timeout() time.Duration {
	return l.timeout
}

// Connect dials the directory, upgrades with StartTLS when configured and
// binds as the service account, or anonymously. TLS certificates are verified
// against the system trust store.
func (l *Ldap) Connect() (*ldap.Conn, error) {
	parsed, err := url.Parse(l.url)
	if err != nil {
		return nil, l.error("connection", err)
	}
	host := parsed.Hostname()
	tlsConfig := &tls.Config{ServerName: host, MinVersion: tls.VersionTLS12}
	dialer := &net.Dialer{Timeout: l.timeout}
	var conn *ldap.Conn
	if parsed.Scheme == "ldaps" {
		conn, err = ldap.DialURL(l.url, ldap.DialWithDialer(dialer), ldap.DialWithTLSConfig(tlsConfig))
	} else {
		conn, err = ldap.DialURL(l.url, ldap.DialWithDialer(dialer))
		if err == nil {
			conn.SetTimeout(l.timeout)
			if l.starttls {
				if err := conn.StartTLS(tlsConfig); err != nil {
					conn.Close()
					return nil, l.error("starttls", err)
				}
			}
		}
	}
	if err != nil {
		return nil, l.error("connection", err)
	}
	conn.SetTimeout(l.timeout)
	dn, password := "", ""
	if l.bind != nil {
		dn, password = l.bind.DN, l.bind.Password
	}
	if err := conn.Bind(dn, password); err != nil {
		conn.Close()
		return nil, l.error("bind", err)
	}
	return conn, nil
}

// Probe connects, binds and closes: startup fails when the directory or bind is
// unavailable.
func (l *Ldap) Probe() error {
	conn, err := l.Connect()
	if err != nil {
		return err
	}
	return conn.Close()
}

func (l *Ldap) error(action string, err error) error {
	message := strings.ReplaceAll(err.Error(), l.url, "[LDAP URL redacted]")
	if l.bind != nil && l.bind.Password != "" {
		message = strings.ReplaceAll(message, l.bind.Password, "[redacted]")
	}
	return fmt.Errorf("LDAP %s failed: %s", action, message)
}
