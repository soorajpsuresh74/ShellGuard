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
-   Password hashing (Argon2), account lockout, and TOTP-based MFA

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
    │       Database          │
    │  PostgreSQL / MySQL     │
    └─────────────────────────┘
                  │
                  ▼
    ┌─────────────────────────┐
    │        Cache            │
    │        Redis            │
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

### Run the IAM Backend Server

(uses `src/main.rs`)

``` bash
cargo run
```

### Run the Admin Console (TUI)

(uses `src/bin/iamctl.rs`)

``` bash
cargo run --bin iamctl
```

------------------------------------------------------------------------

## Usage

``` bash
# Launch CLI admin console
cargo run --bin iamctl

# Example commands (once API is connected)
iamctl login
iamctl users list
iamctl roles create
```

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

If you find a security vulnerability, please **report it privately** at:

    security@yourproject.org

Do **not** open public issues for security bugs.

------------------------------------------------------------------------

## Contact / Community

-   GitHub: https://github.com/soorajpsuresh74/ShellGuard\
-   Issues: https://github.com/soorajpsuresh74/ShellGuard/issues

------------------------------------------------------------------------
