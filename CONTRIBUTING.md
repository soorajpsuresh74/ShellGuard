# Contributing to ShellGuard

Thanks for helping! Please read [docs/architecture.md](docs/architecture.md) first: the crate boundaries matter.

## Setup

```bash
git clone https://github.com/soorajpsuresh74/ShellGuard && cd ShellGuard
cargo test -p shellguard-core -p shellguard-store-sqlite -p shellguard-server
./scripts/dev.sh        # server + admin TUI together
```

## Rules

- `shellguard-core` must not depend on axum or any concrete database.
- HTTP handlers stay thin: parse, call core, map errors. No business logic in `shellguard-server`.
- New storage = a new crate implementing `shellguard_core::store::Store`.
- Run `cargo fmt` on the server crates and `cargo clippy` before pushing.
- Never log secrets, passwords or tokens.
- Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:` ...).
- Security bugs: follow [SECURITY.md](SECURITY.md), not public issues.

## Automation

Claude Code can work on issues (`@claude`) and open weekly roadmap PRs. See [docs/automation.md](docs/automation.md). Treat its PRs like any other contributor's.
