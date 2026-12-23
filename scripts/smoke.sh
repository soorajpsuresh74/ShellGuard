#!/bin/bash
# End-to-end smoke test: builds the server, starts it on a temp data dir, exercises
# login / refresh rotation / reuse detection / logout over HTTP and checks nothing sensitive is stored or logged.
set -u
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cargo build -p shellguard-server 2>&1 | tail -2
D=$(mktemp -d); export SHELLGUARD_DATA_DIR=$D SHELLGUARD_ADMIN_PASSWORD=smoke-pass-123 SHELLGUARD_BIND=127.0.0.1:18080
$CARGO_TARGET_DIR/debug/shellguard-server > $D/log 2>&1 &
PID=$!; for i in $(seq 1 30); do curl -fs localhost:18080/healthz >/dev/null 2>&1 && break; sleep 0.3; done
U=http://127.0.0.1:18080
echo "healthz: $(curl -s $U/healthz)"
j(){ curl -s -o $D/body -w "%{http_code}" -H 'content-type: application/json' -d "$2" $U$1; echo " $(cat $D/body | cut -c1-110)"; }
echo "--- wrong password";   j /api/login '{"username":"admin","password":"nope"}'
echo "--- unknown user";     j /api/login '{"username":"ghost","password":"nope"}'
echo "--- good login";       j /api/login '{"username":"admin","password":"smoke-pass-123"}'
curl -s -H 'content-type: application/json' -d '{"username":"admin","password":"smoke-pass-123"}' $U/api/login > $D/login.json
R1=$(python3 -c "import json;print(json.load(open('$D/login.json'))['refresh_token'])")
echo "expires_in: $(python3 -c "import json;print(json.load(open('$D/login.json'))['expires_in'])") tenant: $(python3 -c "import json;print(json.load(open('$D/login.json'))['tenant'])")"
echo "--- DB check: refresh tokens stored hashed?"
python3 - <<PY
import sqlite3
c=sqlite3.connect("$D/shellguard.db")
print(c.execute("select substr(token_hash,1,16)||'...', length(token_hash) from refresh_tokens limit 1").fetchall())
print("plaintext token present in db:", c.execute("select count(*) from refresh_tokens where token_hash=?",("$R1",)).fetchone()[0])
PY
echo "--- refresh #1";       j /api/refresh "{\"refresh_token\":\"$R1\"}"
echo "--- refresh REUSE of old token (expect 401)"; j /api/refresh "{\"refresh_token\":\"$R1\"}"
echo "--- logout";           j /api/logout "{\"refresh_token\":\"$R1\"}"
echo "--- server log mentions password/token?"; grep -ci "smoke-pass\|$R1" $D/log
echo "--- RSS (KB): $(grep VmRSS /proc/$PID/status | awk '{print $2}')"
kill $PID; ls -l $D | awk '{print $1, $9}' | tail -4
