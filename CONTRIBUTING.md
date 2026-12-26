# Contributing

This sandbox is maintained upstream as part of the `training-library` curriculum and mirrored cleanly via `git subtree`.

- Open bug reports or lab suggestions using `.github/ISSUE_TEMPLATE/lab-issue.md`.
- Keep changes minimal, reproducible under stable Rust (`>= 1.88`, Edition 2024), passing `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`, and free of real credentials.
- Avoid automated Dependabot or Renovate dependency-bump PRs on mirrored template repos to keep subtree history clean.
