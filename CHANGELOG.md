# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/). Versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- Replaced Neo4j/Redis with an embedded SQLite store (no external services needed).
- Split the server into `shellguard-core`, `shellguard-store-sqlite` and `shellguard-server`.
- `expires_in` is now relative seconds (it was an absolute timestamp, breaking clients).

### Fixed
- Memory growth under login load: password hashing is now bounded by a pool, with `mimalloc` and a capped blocking-thread pool (10 logins: 177 MB -> 36 MB RSS). Overload returns `503` + `Retry-After`.

### Security
- JWT secret is configured/generated instead of hardcoded.
- Refresh tokens are stored hashed, rotated on use, with reuse detection.
- Removed default `admin/admin` and test-user credentials; no sensitive data in logs.
