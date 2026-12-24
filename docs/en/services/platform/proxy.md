# Edge proxy & DNS

**Profile** `proxy` · **toggle** `LDS_ENABLE_PROXY` · **image** `nginxproxy/nginx-proxy:1.11`

The edge router: `nginx-proxy` auto-discovers containers and serves `*.test`, while dnsmasq answers `*.test` → `127.0.0.1`. You never edit a vhost for a normal project.

| | |
| --- | --- |
| **From the host** | `localhost:80` (443 with HTTPS) |
| **From `lds-network`** | `proxy:80` |
| **Web UI** | — |

## Quick start

```bash
# any container with these two vars is served at http://name.test
VIRTUAL_HOST=myapp.test
VIRTUAL_PORT=3000
# and must join the shared network
networks: [lds-network]
```

## Data & reset

No data volume; the Docker socket is mounted so it can watch containers.

Reset: `./lds.sh restart proxy`

## Notes

- dnsmasq runs on host port 53 (UDP/TCP) and needs adapter DNS pointed at `127.0.0.1` — or use `./lds.sh hosts-sync`.
- `DEFAULT_HOST` handles requests for unknown names; `configs/proxy/vhost.d/` holds per-host overrides.
- HTTPS is an overlay, not a profile: `LDS_ENABLE_HTTPS=true` adds the 443 listener with a `*.test` cert (`./lds.sh certs`). See [`14 · DNS`](../../14-dns.md).

- `WEB_HOST_PORT` (default `80`) is the published edge port; `DNS_HOST_PORT` (default `53`, UDP **and** TCP) is dnsmasq.
- The suffix is hard-coded in **two** places — `configs/nginx/default.conf` and `configs/dns/dnsmasq.conf`; change both together or names stop resolving.
- `proxy` is also the right profile for non-PHP apps (Go, Node, Java): it is shared with `php`, so you do not need the PHP runtime just to get `<name>.test`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
