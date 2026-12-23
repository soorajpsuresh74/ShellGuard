# Architecture

```
          apps (OIDC, soon)            admin humans
                 │                      │         │
                 ▼                      ▼         ▼
        ┌────────────────────┐      TUI (cli)   web
        │ shellguard-server  │◄──────── HTTP ─────┘
        │ axum routes, config│
        └─────────┬──────────┘
                  │ calls
        ┌─────────▼──────────┐
        │  shellguard-core   │  domain, AuthService, tokens, passwords
        │  (no HTTP, no DB)  │  defines trait `Store`
        └─────────▲──────────┘
                  │ implements
        ┌─────────┴──────────────┐
        │ shellguard-store-sqlite │  (postgres crate later)
        └─────────────────────────┘
```

Editable diagram: [architecture.drawio](architecture.drawio) (open in draw.io / diagrams.net or the VS Code Draw.io extension).

## Crates

| Crate | Role | May depend on |
|---|---|---|
| `shellguard-core` | Domain types, `Store` trait, auth/token/password logic | no web or DB crates |
| `shellguard-store-sqlite` | `Store` on SQLite, schema in `schema.sql` | core |
| `shellguard-server` | Binary: config, routing, bootstrap | core, stores |
| `cli` | Admin TUI (Ratatui) | `common` |
| `web` | Web admin (Leptos) | `common` |
| `common` | Shared DTOs for the clients | none |

Planned: a single typed `shellguard-client` crate that replaces the duplicated HTTP code in `cli` and `web`,
and a `shellguard-oidc` crate for OAuth2/OIDC flows.

## Repository layout

```
crates/    workspace members
deploy/    Dockerfile, docker-compose.yml
scripts/   developer scripts (dev.sh)
docs/      design and operations docs
.github/   CI, dependabot, templates
```

## Configuration

Environment variables only; see the table in the README.

## Data

SQLite file at `$SHELLGUARD_DATA_DIR/shellguard.db` (WAL mode). Schema: `crates/shellguard-store-sqlite/src/schema.sql`,
applied idempotently on startup. Versioned migrations arrive with the first schema change.
