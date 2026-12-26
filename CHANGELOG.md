# Changelog

All notable changes to `taskflow-rust-sdet-sandbox` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-26

### Added
- Initial Rust stable Cargo workspace (`taskflow-core`, `taskflow-client`, `taskflow-cli`) targeting Rust Edition 2024 and MSRV `1.88`.
- Cross-platform `doctor` preflight (`scripts/doctor.sh`, `scripts/doctor.ps1`, and `cargo run --locked -p taskflow-cli -- doctor`).
- Offline `wiremock` HTTP tests, `assert_cmd` CLI tests, `proptest` property tests, `insta` snapshot tests, and `criterion` benchmark harness.
- Protected `fixtures/` with intentional broken code/CI/safety samples, clean `fixtures/solutions/`, and automated negative checks.
- Pinned GitHub Actions CI workflow enforcing `rustfmt --check`, `clippy -D warnings`, `--locked` test execution, and negative fixture validation.
