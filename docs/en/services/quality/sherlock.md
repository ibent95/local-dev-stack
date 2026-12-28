# Sherlock

**Profile** `sherlock` · **toggle** `LDS_ENABLE_SHERLOCK` · **image** `sherlock/sherlock:0.16.0`

Find possible public accounts for a username using the official Sherlock CLI.
LDS adds a web interface; the upstream image itself is CLI-only.

| | |
| --- | --- |
| **From the host** | `localhost:4550` (bound to loopback) |
| **From `lds-network`** | `sherlock:8080` |
| **Web UI** | `localhost:4550` or `sherlock.test` via proxy and DNS |
| **Login** | None; local/trusted environments only |

## Quick start

```bash
./lds.sh up sherlock
./lds.sh tools sherlock --help
./lds.sh tools sherlock YOUR_USERNAME --site GitHub --csv
```

On Windows, use `lds.bat` instead of `./lds.sh`. The CLI runs a separate
one-shot container and does not require the web service to be running. For
`sherlock.test`, the `proxy` and `dns` services must also be running and the
hostname must resolve locally.

In the web UI, enter a username and optionally a comma-separated list of exact
Sherlock site names. It runs one web search at a time, shows the latest 50 web
searches, and offers TXT and CSV downloads. Usernames in the web form are
restricted to 1–64 ASCII letters, digits, underscores, dots or hyphens, starting
with a letter, digit or underscore. The CLI accepts the upstream options.

## Data and configuration

- Web jobs, output and reports persist in `data/sherlock/jobs/<id>/`. CLI
  reports default to `data/sherlock/` and are not listed in web history.
- Set `LDS_ENABLE_SHERLOCK=true` in `.env` to include it in the default run-set.
  `SHERLOCK_HOST` and `SHERLOCK_HOST_PORT` change its hostname and host port.
- `SHERLOCK_REQUEST_TIMEOUT` (default 30 seconds, range 1–120) and
  `SHERLOCK_JOB_TIMEOUT` (default 900 seconds, range 30–7200) limit web
  searches; CLI options control CLI searches separately. Memory defaults to
  `SHERLOCK_MEM_LIMIT=768m`.

## Privacy and limitations

- Each search sends the username to external websites. Sherlock can also
  contact GitHub for site information, exclusions and version checks. Results
  can include false positives or miss sites; verify matches independently.
- The UI has **no authentication**. Its direct host port is loopback-only, but
  it is reachable from `lds-network` and through the LDS proxy, which may be
  exposed beyond the host. Do not publish it to untrusted networks.
- Search metadata and reports remain on disk until manually removed. Treat them
  as potentially sensitive; stopping the container does not erase them.

---

Back to [Dashboard & data tools](../../15-data-tools.md) or the [ports map](../../12-ports.md).
