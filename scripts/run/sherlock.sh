#!/usr/bin/env bash
# Run the official Sherlock CLI with its reports persisted under data/sherlock.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
if [ "$#" -eq 0 ]; then
  echo "usage: lds tools sherlock <username> [options...] (or --help)" >&2
  exit 2
fi
cd "$ROOT"
exec docker compose run --rm --no-deps -T --env "VIRTUAL_HOST=" --entrypoint sherlock sherlock "$@"
