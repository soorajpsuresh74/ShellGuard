# Shell Guard

**Shell Guard** is an **open-source, lightweight Identity and Access
Management (IAM) system** built with **Rust** and a **terminal-based
admin console using Ratatui**. It provides developers and administrators
a modern, secure, and developer-friendly alternative to heavy IAM
platforms like Keycloak.

------------------------------------------------------------------------

## Features

### User Authentication & Management

-   Register, login, and manage users securely\
-   Password hashing (Argon2); account lockout and TOTP-based MFA are planned

### Role-Based Access Control (RBAC)

-   Define roles and permissions\
-   Assign roles to users\
-   Fine-grained access control with a policy engine

### OAuth2 / OpenID Connect (OIDC)

-   Support for modern authentication flows\
-   JWT access tokens and refresh tokens

### Terminal Admin Console (TUI)

-   Manage users, roles, clients, and audit logs from the terminal\
-   Interactive menus and forms with Ratatui

### Audit Logging & Security Monitoring

-   Track login attempts, token issuance, and configuration changes

### Developer-Friendly & Open Source

-   Modular architecture\
-   REST APIs for backend interaction\
-   Fully open-source and extendable

------------------------------------------------------------------------

## Architecture Overview

    ┌─────────────────────────┐
    │   Ratatui Admin Console │  (CLI TUI)
    │  - Login UI             │
    │  - Users / Roles / Apps │
    └─────────────▲───────────┘
                  │ HTTPS (REST API)
                  ▼
    ┌─────────────────────────┐
    │       IAM Backend       │  (Rust)
    │  - Auth Service         │
    │  - Token Service        │
    │  - Policy Engine        │
    │  - Admin APIs           │
    │  - Audit Logs           │
    └─────────────▲───────────┘
                  │
                  ▼
    ┌─────────────────────────┐
    │       Storage           │
    │  SQLite (embedded, now) │
    │  PostgreSQL (planned)   │
    └─────────────────────────┘

------------------------------------------------------------------------

## Installation

``` bash
git clone https://github.com/soorajpsuresh74/ShellGuard.git
cd ShellGuard
```

### Clean the project (fixes dependency and build issues)

``` bash
cargo clean
```

### Build the project

``` bash
cargo build
```

------------------------------------------------------------------------

## Running the Application

No external database is needed: ShellGuard stores everything in an embedded
SQLite file under `./data`.

### Docker

``` bash
docker compose -f deploy/docker-compose.yml up --build
docker compose -f deploy/docker-compose.yml logs shellguard   # first run prints the generated admin password once
```

### From source

``` bash
SHELLGUARD_ADMIN_PASSWORD=choose-a-password cargo run -p shellguard-server
cargo run -p cli                 # admin console (TUI)
./scripts/dev.sh                 # dev helper: server + TUI together
```

### Configuration (environment variables)

| Variable | Default | Meaning |
|---|---|---|
| `SHELLGUARD_BIND` | `0.0.0.0:8080` | listen address |
| `SHELLGUARD_DATA_DIR` | `./data` | database and key files |
| `SHELLGUARD_JWT_SECRET` | generated + persisted | signing secret (min 32 chars) |
| `SHELLGUARD_ADMIN_PASSWORD` | generated, logged once | initial admin password (first run only) |
| `SHELLGUARD_ISSUER` | `http://localhost:8080` | token `iss` claim |
| `SHELLGUARD_ACCESS_TTL_SECS` | `900` | access token lifetime |
| `SHELLGUARD_REFRESH_TTL_SECS` | `604800` | refresh token lifetime |
| `SHELLGUARD_HASH_CONCURRENCY` | `min(cores, 4)` | max simultaneous password hashes (~19 MiB each); this bounds hashing memory |
| `SHELLGUARD_HASH_QUEUE_MS` | `2000` | how long a login waits for a hashing slot before getting `503` + `Retry-After` |

------------------------------------------------------------------------

## Project Status

ShellGuard is **early-stage (pre-alpha)**. Not yet suitable for production.

| Area | Status |
|---|---|
| Password login, refresh (rotation + reuse detection), logout | Working |
| Argon2 hashing, hashed refresh tokens, no default credentials | Working |
| Terminal admin console | Login + dashboard only |
| OAuth2 / OIDC (authorize, token, JWKS, discovery) | Planned (next) |
| Asymmetric token signing (EdDSA/RS256) | Planned (next) |
| MFA (TOTP / WebAuthn), audit log, admin API | Planned |
| RBAC / policy engine | Schema only |

------------------------------------------------------------------------

## Roadmap

-   Multi-Factor Authentication (TOTP / WebAuthn)\
-   LDAP / Active Directory integration\
-   SAML / federation support\
-   Plugin system for custom extensions\
-   Theming for TUI console

------------------------------------------------------------------------

## Contributing

We welcome contributions! Please see
[`CONTRIBUTING.md`](CONTRIBUTING.md) for guidelines on:

-   How to fork and create feature branches\
-   Code style and commit message standards\
-   Submitting pull requests

------------------------------------------------------------------------

## License

This project is licensed under the **MIT License** -- see
[`LICENSE`](LICENSE) for details.

------------------------------------------------------------------------

## Security

Please **do not** open public issues for vulnerabilities. See [`SECURITY.md`](SECURITY.md) for private reporting.

------------------------------------------------------------------------

## Contact / Community

-   GitHub: https://github.com/soorajpsuresh74/ShellGuard\
-   Docs: [`docs/architecture.md`](docs/architecture.md)\
-   Issues: https://github.com/soorajpsuresh74/ShellGuard/issues

------------------------------------------------------------------------
