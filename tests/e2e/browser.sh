#!/usr/bin/env bash
# Run an e2e script against Chromium inside the Playwright image pinned to
# package.json, so visual baselines render with the same browser and fonts on
# every machine. The script connects with exposeNetwork, so the browser reaches
# the app on this machine's loopback without exposing it on the network.
set -euo pipefail
cd "$(dirname "$0")/../.."
version="$(node -p "require('./package.json').devDependencies.playwright")"
port="${E2E_BROWSER_PORT:-3555}"
name="redoaali-playwright-$$"
docker run -d --rm --name "$name" --ipc=host -p "127.0.0.1:${port}:${port}" \
    "mcr.microsoft.com/playwright:v${version}-noble" \
    npx -y "playwright@${version}" run-server --port "$port" --host 0.0.0.0 >/dev/null
trap 'docker stop "$name" >/dev/null' EXIT
for _ in $(seq 1 60); do
    if curl -fs -o /dev/null "http://127.0.0.1:${port}/json" 2>/dev/null \
        || docker logs "$name" 2>&1 | grep -q 'Listening'; then
        break
    fi
    sleep 1
done
E2E_BROWSER_WS="ws://127.0.0.1:${port}/" node "$@"
