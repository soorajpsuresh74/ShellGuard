---
name: shellguard-dev
description: Work on the ShellGuard open-source identity provider (Rust). Use when implementing roadmap items, adding endpoints, storage, auth/OIDC features, gRPC, or performance work in this repo, or when asked "what's next" for ShellGuard.
---

# ShellGuard development

Goal: a lightweight, memory-safe, single-binary open-source IdP (SQLite by default, Postgres later) that is
fast on token verification and authorization checks and honest about password-hashing cost.

## Always start here
1. Read `docs/ROADMAP.md`. Pick the **lowest-numbered unfinished milestone** unless the user names a task.
   Do not start a milestone while an earlier one's blocking item is open (e.g. M0 "first green build").
2. Read `docs/architecture.md` for crate boundaries before touching code.
3. Check the toolchain: `cargo --version`. If Rust is missing, say so; never claim code compiles or tests pass unless you ran them.

## Architecture rules (do not break)
- `shellguard-core`: domain + `Store` trait + auth logic. **No axum, no concrete DB, no HTTP types.**
- `shellguard-store-*`: implement `Store`. One crate per backend. No business logic.
- `shellguard-server`: thin HTTP layer (parse → call core → map errors) + config + bootstrap.
- Public OIDC/OAuth2 endpoints are REST+JSON (standards require it). gRPC (tonic/prost) is for admin API,
  authz `Check`, and streaming only. The `.proto` is the source of truth for typed clients.
- TUI/web talk to the server only through `shellguard-client` (once it exists), never to the DB.
- Dependency versions live in root `[workspace.dependencies]`.

## Security rules
- No default credentials, no secrets in source, never log passwords/tokens/secrets.
- Refresh tokens and client secrets are stored hashed. Rotate on use; reuse revokes sessions.
- Never weaken Argon2 for speed or benchmarks. Bound concurrency instead (memory budget).
- Constant-ish time for unknown vs wrong user. Internal errors never reach clients.
- No `unsafe` (workspace forbids it). Avoid `unwrap`/`expect` outside tests.
- Any change to token, session, crypto or authz code needs tests, including negative cases.

## Performance rules
- Blocking work (SQLite, Argon2) goes to `spawn_blocking`; never block async workers.
- Claims about speed/memory need a benchmark in the repo. Label unmeasured numbers as targets.
- Prefer removing the IdP from the hot path (local JWT verification via JWKS, SSO sessions, caches).

## Definition of done (every task)
1. `cargo fmt -p shellguard-core -p shellguard-store-sqlite -p shellguard-server` and `cargo clippy -p shellguard-core -p shellguard-store-sqlite -p shellguard-server --all-targets`
2. `cargo test -p shellguard-core -p shellguard-store-sqlite -p shellguard-server`
3. New behaviour has tests (storage behaviour: `crates/shellguard-store-sqlite/tests/`)
4. Docs updated: `docs/ROADMAP.md` box ticked (use `[~]` if you could not run it), `CHANGELOG.md`, README table if user-facing
5. Report honestly: what ran, what didn't, what is unverified.

## Conventions
- Conventional Commits. Small PRs per roadmap bullet. Commit/push only when the user asks.
- Config is environment variables only; document any new variable in the README table and `config.rs` header.
- Schema changes: edit `crates/shellguard-store-sqlite/src/schema.sql` (versioned migrations arrive in M3).

## Useful commands
- Dev stack: `./scripts/dev.sh` (bash) · Docker: `docker compose -f deploy/docker-compose.yml up --build`
- Server only: `SHELLGUARD_ADMIN_PASSWORD=dev cargo run -p shellguard-server`
