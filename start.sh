#!/bin/bash

# Exit immediately if a command exits with a non-zero status
set -e

# Define a cleanup function to kill background processes (the server) on exit
cleanup() {
    echo ""
    echo "Shutting down ShellGuard services..."
    kill $(jobs -p) 2>/dev/null || true
}

# Trap EXIT and SIGINT (Ctrl+C) to ensure the server is killed when TUI closes
trap cleanup EXIT SIGINT

echo "=========================================="
echo "   ShellGuard Development Wrapper"
echo "=========================================="

echo "[1/3] Building workspace..."
cargo build --workspace

echo "[2/3] Starting Backend Server..."
# Run server in background, redirecting output to server.log to keep TUI clean
cargo run --quiet --manifest-path crates/server/Cargo.toml > server.log 2>&1 &

echo "      Waiting for server to initialize..."
sleep 2

echo "[3/3] Launching Admin Console..."
cargo run --quiet --manifest-path crates/cli/Cargo.toml