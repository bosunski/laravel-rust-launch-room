#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
state=$(mktemp -d)
worker_pid=''
cleanup() {
    if [[ -n "$worker_pid" ]]; then
        kill "$worker_pid" 2>/dev/null || true
        wait "$worker_pid" 2>/dev/null || true
    fi
    rm -rf "$state"
}
trap cleanup EXIT

wrangler=${WRANGLER_BIN:-$(npm exec --yes --package=wrangler@4.170.0 -- which wrangler)}
export CI=true WRANGLER_SEND_METRICS=false
umask 077
printf 'APP_KEY=base64:%s\n' "$(openssl rand -base64 32)" > "$state/dev.env"
"$wrangler" dev --local --config workers/wrangler.jsonc --persist-to "$state" \
    --env-file "$state/dev.env" --ip 127.0.0.1 --port 0 --inspector-port 0 > "$state/wrangler.log" 2>&1 &
worker_pid=$!
for ((attempt=0; attempt<120; attempt++)); do
    url=$(sed -nE 's/.*Ready on (http:\/\/127\.0\.0\.1:[0-9]+).*/\1/p' "$state/wrangler.log" | tail -1)
    if [[ -n "$url" ]]; then
        node workers/smoke.mjs "$url" || { cat "$state/wrangler.log"; exit 1; }
        exit 0
    fi
    if ! kill -0 "$worker_pid" 2>/dev/null; then
        break
    fi
    sleep 1
done
cat "$state/wrangler.log"
exit 1
