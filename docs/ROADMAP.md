# ShellGuard Roadmap

The single source of truth for "what is left". Tick boxes as work lands; keep entries small and verifiable.
Performance numbers are **targets**, not measurements, until the benchmark harness (M8) publishes real ones.

Legend: `[x]` done · `[~]` done but unverified (not yet compiled/tested on a real toolchain) · `[ ]` todo

## M0 — Foundation
- [x] SQLite storage replaces Neo4j/Redis; no external services
- [x] Crate split: `shellguard-core`, `shellguard-store-sqlite`, `shellguard-server`
- [x] Env-based config, no default credentials, hashed refresh tokens with rotation + reuse detection
- [x] CI, Docker, docs, SECURITY/CONTRIBUTING, CODEOWNERS, PR template scaffolding
- [x] `cargo build` / `clippy` / `test` green locally (WSL, Rust 1.95) and `scripts/smoke.sh` end-to-end passes
- [ ] **First green GitHub Actions run** (needs a push)
- [ ] Turn on `clippy -D warnings`

## Automation
- [~] `@claude` workflow and weekly roadmap autopilot (see `docs/automation.md`; needs `ANTHROPIC_API_KEY` secret + branch protection)

## M1 — Security core & memory safety under load
- [ ] Asymmetric signing (EdDSA, optional RS256) with key store, `kid`, rotation; remove HS256
- [ ] JWKS endpoint (`/.well-known/jwks.json`)
- [ ] Argon2 parameters in config (OWASP-profile presets); rehash-on-login when params change
- [x] Bounded hashing pool (`SHELLGUARD_HASH_CONCURRENCY`, queue timeout); overflow → `503` + `Retry-After`. Tested in WSL: 10 sequential logins 177 MB → 36 MB RSS; 200 logins at client concurrency 64 peak 124 MB (was unbounded)
- [ ] Rate limiting + account lockout (per user, per IP)
- [ ] Audit log table + events (login ok/fail, token issue/refresh/revoke, admin changes)
- [x] Release profile (`lto="fat"`, `codegen-units=1`, `strip`) + mimalloc allocator. `panic="abort"` deliberately NOT used: a panic must not take down the whole IdP
- [ ] Express the limit as a memory budget (derive concurrency from MB) instead of a raw count
- Done when: tokens verify offline with the JWKS; a load test cannot push RSS past the configured budget.

## M2 — OAuth 2.1 / OIDC
- [ ] `clients` table + management (public/confidential, redirect URIs, secrets hashed)
- [ ] Discovery `/.well-known/openid-configuration`
- [ ] `/authorize` (auth code + PKCE required), `/token`, `/userinfo`, `/introspect`, `/revoke`, `/logout` (RP-initiated)
- [ ] Client credentials + device flow
- [ ] Server-rendered login & consent pages (inside the binary)
- [ ] SSO browser sessions (secure cookie): repeat logins skip password hashing
- [ ] Pass the OpenID Foundation conformance suite (Basic + Config OP profiles)
- Done when: a stock OIDC client library (e.g. Next.js/Spring) logs in against ShellGuard unmodified.

## M3 — Storage performance & scale
- [ ] SQLite: read-connection pool + single batching writer (today: one `Mutex<Connection>`)
- [ ] Bounded in-memory user cache (TTL, size cap)
- [ ] Versioned migrations (replace idempotent `schema.sql` apply)
- [ ] Postgres backend crate `shellguard-store-postgres` behind the same `Store` trait
- [ ] Shared session/rate-limit state strategy for multi-node (Postgres or optional Redis)

## M4 — Protocols & typed clients
- [ ] `proto/` + `shellguard-proto` (tonic + prost; vendored protoc so contributors need no install)
- [ ] gRPC admin service (users, roles, clients, tenants, sessions) calling core
- [ ] gRPC authz `Check` + audit event stream
- [ ] `shellguard-client` crate; migrate TUI and web onto it, delete duplicated HTTP code and `common` DTOs
- [ ] REST admin API + OpenAPI spec for non-gRPC users
- [ ] Rename `cli`→`shellguard-tui`, `web`→`shellguard-web`; flatten `#[path]` / `.methods.rs` layout
- Public OIDC endpoints stay REST+JSON (standards). gRPC is for admin/authz/streaming only.

## M5 — Authentication features
- [ ] TOTP MFA + recovery codes
- [ ] WebAuthn / passkeys (passwordless login; no Argon2 on the hot path)
- [ ] Password reset + email verification (SMTP)
- [ ] Social login / external IdP federation (Google, GitHub, Microsoft)

## M6 — Authorization
- [ ] Enforce RBAC on admin APIs (tables exist; nothing checks them yet)
- [ ] In-memory ReBAC graph for `Check` (relationship tuples, Zanzibar-style)
- [ ] Policy tests + property tests for the evaluator

## M7 — Enterprise & integrations
- [ ] Multi-tenancy end to end (per-tenant keys, branding, config)
- [ ] SAML 2.0, LDAP/AD sync, SCIM 2.0
- [ ] Outbound **webhooks** for events (signed, retried, dead-lettered)
- [ ] Config-as-code: `shellguard apply -f config.yaml`; Terraform provider
- [ ] Keycloak import tool

## M8 — Production hardening & proof
- [ ] Benchmark harness (`oha`/`k6` + `criterion`) in CI with regression gates
- [ ] Publish reproducible comparison vs Keycloak/Zitadel/Authentik (idle RSS, cold start, logins/GB, token verify/s, `Check`/s, p99)
- [ ] Fuzzing (token/JWT/URL parsing), threat model doc, independent security audit
- [ ] Helm chart / K8s operator, OpenTelemetry metrics + tracing, health/readiness probes
- [ ] Signed releases (cosign), SBOM, reproducible builds
- [ ] Docs site, migration guides, SDK examples; 1.0

## Targets (to be validated in M8)
| Metric | Target |
|---|---|
| Idle RSS | < 30 MB |
| Cold start | < 100 ms |
| Memory ceiling under load | configurable; enforced by the hashing pool |
| Offline token verify | no IdP call (JWKS) |
| Password login | bounded by Argon2 cost by design; never weakened for speed |
