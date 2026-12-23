## What and why
<!-- Link the roadmap item (docs/ROADMAP.md) or issue. Keep PRs to one roadmap bullet where possible. -->

## How it was tested
<!-- Commands you ran and their result. Say plainly what you did NOT run. -->

## Checklist
- [ ] `cargo fmt -p shellguard-core -p shellguard-store-sqlite -p shellguard-server`
- [ ] `cargo clippy` clean for touched crates
- [ ] `cargo test` passes (new behaviour has tests, including negative cases)
- [ ] `docs/ROADMAP.md` box ticked (`[~]` if unverified) and `CHANGELOG.md` updated
- [ ] README / config table updated if user-facing behaviour or env vars changed
- [ ] Architecture rules respected (core has no HTTP/DB; handlers stay thin)

## Security review (required for token, session, crypto, authz or storage changes)
- [ ] No secrets, default credentials or tokens added; nothing sensitive logged
- [ ] Secrets/tokens stored hashed where applicable; errors do not leak internals
- [ ] Failure paths tested (wrong input, expired, reused, overload)
- [ ] N/A: this PR does not touch security-sensitive code

## Performance impact
- [ ] None / [ ] Measured with `scripts/bench-memory.sh` (paste before/after)

## AI assistance
- [ ] This PR was (partly) written by an AI tool; I have read and understood every changed line
