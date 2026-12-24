# OWASP ZAP

**Profile** `zap` · **toggle** `LDS_ENABLE_ZAP` · **image** `ghcr.io/zaproxy/zaproxy:stable`

DAST scanner for **running** apps: the full ZAP desktop (WebSwing) in the browser, plus the ZAP proxy/API port for automation.

| | |
| --- | --- |
| **From the host** | `localhost:4510` (API `:4512`) |
| **From `lds-network`** | `zap:8080` |
| **Web UI** | `zap.test` / `localhost:4510` |

## Quick start

```bash
# run the desktop UI
./lds.sh zap-webswing
start http://localhost:4510

# or drive the API
curl -s http://localhost:4512/JSON/core/view/version/
```

## Data & reset

Bind-mounted `data/zap/`.

Reset: `./lds.sh restart zap`

## Notes

- It scans `*.test` apps from inside the network: a second dnsmasq view in the `dns` container (10.99.0.53 on `lds-dnsnet`) answers `*.test` with the proxy container IP.
- Runtime data is bind-mounted at `data/zap/` (`/zap/wrk`, `/home/zap`).
- ZAP records whatever it saw in the session; nothing is pushed anywhere.

- It needs the proxy: start with `./lds.sh up proxy zap` and open `zap.test/zap` (the desktop UI boots lazily on first visit).
- After updating the stack, rebuild the dns image once (`./lds.sh up --rebuild proxy`) so the in-network `*.test` view exists.
- Capped by `ZAP_MEM_LIMIT` (~2 GB); `ZAP_VERSION` defaults to the rolling `stable` tag — pin it for reproducible scans.
- The target app must be running; ZAP only sees what is up.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
