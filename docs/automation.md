# Dev automation

Two GitHub workflows run Claude Code against this repo. Both follow `CLAUDE.md` and the
`shellguard-dev` skill, and both **only open PRs: they never merge or push to `main`.**

| Workflow | Trigger | What it does |
|---|---|---|
| `claude.yml` | `@claude` in an issue/PR comment or review, or the `claude` label on an issue | Answers questions, implements the request on a branch, opens/updates a PR |
| `roadmap-autopilot.yml` | Mondays 06:00 UTC, or manually (Actions → Run workflow, optional task text) | Takes the next unchecked item in `docs/ROADMAP.md`, implements it with tests, opens a PR labelled `autopilot`. Skips if one is already open. |

## One-time setup

1. Add the repository secret `ANTHROPIC_API_KEY` (Settings → Secrets and variables → Actions).
   Alternative: run `/install-github-app` in Claude Code to install the GitHub app and secret together.
2. Create labels `claude`, `autopilot`, `roadmap`.
3. Branch protection on `main`: require PR + passing CI + review **from Code Owners** (`.github/CODEOWNERS`); disallow force-push.
   This is the real safety net, so do not skip it.
4. Settings → Actions → General: allow workflows to create pull requests.

## Safety and cost

- Only users with write access can trigger `claude.yml`; issue text from strangers is never an instruction channel.
- Autopilot reads only repo-owned files (the roadmap), has a turn cap and a 60-minute timeout, and runs weekly.
  Every run spends API credits: lower the cron frequency or disable the workflow to cap spend.
- Tools are allow-listed (cargo, git, limited gh). Workflows, CLAUDE.md and SECURITY.md are off limits to the autopilot.
- `.github/CODEOWNERS` makes the owner a required reviewer for security-critical crates and for the automation files themselves (workflows, `CLAUDE.md`, `.claude/`, `SECURITY.md`), so an AI PR cannot change its own rules unreviewed.
- Review PRs like any contributor's: security-sensitive code (tokens, sessions, crypto, authz) needs a careful human read.
- Pin third-party actions to commit SHAs once the project is public.
