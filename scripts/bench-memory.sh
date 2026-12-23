#!/bin/bash
# Memory/latency check under login load (release build).
# Usage: scripts/bench-memory.sh [total_logins=200] [client_concurrency=64]
# Reports cold start, idle RSS, peak RSS, HTTP status counts and wall time.
set -u
cd "$(dirname "$0")/.."
N="${1:-200}"; C="${2:-64}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cargo build --release -p shellguard-server 2>&1 | tail -1
D=$(mktemp -d)
export SHELLGUARD_DATA_DIR=$D SHELLGUARD_ADMIN_PASSWORD=bench-pass-1 SHELLGUARD_BIND=127.0.0.1:18082
"$CARGO_TARGET_DIR/release/shellguard-server" > "$D/log" 2>&1 &
PID=$!
S=$(date +%s%N)
until curl -fs localhost:18082/healthz >/dev/null 2>&1; do sleep 0.01; done
echo "cold start to healthy : $(( ($(date +%s%N)-S)/1000000 )) ms"
echo "idle RSS              : $(awk '/VmRSS/{printf "%.1f", $2/1024}' /proc/$PID/status) MB"
S=$(date +%s%N)
seq "$N" | xargs -P "$C" -I{} curl -s -o /dev/null -w "%{http_code}\n" -H 'content-type: application/json' \
  -d '{"username":"admin","password":"bench-pass-1"}' localhost:18082/api/login | sort | uniq -c | sed 's/^/status                : /'
echo "wall time             : $(( ($(date +%s%N)-S)/1000000 )) ms for $N logins at client concurrency $C"
echo "peak RSS under load   : $(awk '/VmHWM/{printf "%.1f", $2/1024}' /proc/$PID/status) MB"
sleep 2
echo "RSS 2s after load     : $(awk '/VmRSS/{printf "%.1f", $2/1024}' /proc/$PID/status) MB"
grep -m1 "password hashing" "$D/log" | sed 's/^.*INFO //' | sed 's/^/config                : /'
kill $PID
