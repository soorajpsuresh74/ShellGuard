#!/bin/bash
# Development wrapper: builds, starts the server in the background, then opens the admin TUI.
set -e
cd "$(dirname "$0")/.."

cleanup() {
    echo ""
    echo "Shutting down ShellGuard services..."
    kill $(jobs -p) 2>/dev/null || true
}
trap cleanup EXIT SIGINT

# DEV ONLY: a fixed admin password so you can log in without reading server.log.
export SHELLGUARD_ADMIN_PASSWORD="${SHELLGUARD_ADMIN_PASSWORD:-admin-dev-password}"
export SHELLGUARD_DATA_DIR="${SHELLGUARD_DATA_DIR:-./data}"

echo "[1/3] Building workspace..."
cargo build --workspace

echo "[2/3] Starting server (log: server.log)..."
cargo run --quiet -p shellguard-server > server.log 2>&1 &

echo "      Waiting for server..."
for _ in $(seq 1 30); do
    if curl -fs http://127.0.0.1:8080/healthz >/dev/null 2>&1; then break; fi
    sleep 1
done

echo "[3/3] Launching Admin Console (user: admin, password: $SHELLGUARD_ADMIN_PASSWORD)"
cargo run --quiet -p cli
