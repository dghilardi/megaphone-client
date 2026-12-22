# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.9] 2026-12-22

### Added

- Re-export `client::Error` and `client::DelayedResponseError` so callers can name and match the client errors.

### Changed

- Refresh README with brand banner, `progress` event quick start (`MEGAPHONE_ALLOW_CONSUMER_WRITE=false`), limitations, and license section.
- Update Cargo metadata (`description`, `keywords`, `homepage`, `documentation`) and configure docs.rs to build with the `client` feature enabled.
- Replace the outdated crate-level rustdoc introduction and expand public API documentation.

## [0.10.8] 2026-12-14

### Changed

- Shorten the README and link it to the documentation site, which is also set as the package homepage.

## [0.10.7] 2026-12-14

### Fixed

- Assemble NDJSON records across HTTP frames, including split UTF-8 characters.
- Retry transient read failures with backoff and close subscriptions when a channel expires. Dropping the last subscription cancels the active request.
- Keep the event deduplication buffer bounded. A capacity of zero disables deduplication.

## [0.10.6] 2026-12-14

### Security

- Require `serde_json` 1.0.157 or newer for fixes to JSON deserialization.

## [0.10.5] 2026-12-01

### Changed

- Update Rust dependencies and exercise the optional client in CI.

## [0.10.4] 2024-04-21
### Fixed
- Fix optional dependencies for client feature

## [0.10.3] 2024-03-22
### Added
- protocol negotiation on channel create

## [0.10.2] 2024-03-03
### Changed
- Add default value for deprecated fields

## [0.10.1] 2024-03-02
### Added
- Serialization and deserialization traits to all dtos

## [0.10.0] 2024-02-26
### Changed
- Separate produce and consumer addresses from channel_id

### Deprecated
- `channel_id` fields usage in favor of `produce_address` and `consume_address`

## [0.9.7] 2024-02-25

## [0.9.6] 2024-02-25
### Changed
- Update dependencies

## [0.9.5] 2024-02-25
