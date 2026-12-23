# Security Policy

ShellGuard is pre-alpha and **not yet recommended for production use**.

## Reporting a vulnerability

Please do **not** open a public issue. Use GitHub's private vulnerability reporting:
<https://github.com/soorajpsuresh74/ShellGuard/security/advisories/new>

Include affected version/commit, reproduction steps and impact. We aim to acknowledge reports within
72 hours and will credit reporters unless they prefer otherwise.

## Scope

Authentication, token handling, session management, authorization checks, and the storage layer.

## Design principles

- No default credentials; the initial admin password is supplied or generated and shown once.
- Passwords: Argon2id. Refresh tokens: random, stored only as SHA-256 hashes, rotated on use, reuse revokes sessions.
- Secrets come from the environment or a permission-restricted file, never from source code.
