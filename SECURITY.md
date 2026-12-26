# Security Policy

## Educational / Intentional-Bug Disclaimer

Files under `fixtures/` (`a2_borrow_broken.rs`, `a3_error_broken.rs`, `b4_unsafe_secret_broken.rs`, `b5_ci_broken.yml`, `b5_deny_broken.toml`, `tasks_invalid_schema.json`) contain **intentional compiler errors, unsafe blocks, placeholder credential patterns, and insecure CI configurations** strictly for hands-on SDET training labs.

Never copy broken patterns from `fixtures/` into production software, and never commit real credentials, tokens, or internal registry URLs to any fork or template copy.

## Reporting Issues

To report an unintended vulnerability in the sandbox crates, CI configuration, or documentation, email **me@jonsalud.net** with reproduction steps and expected behavior.
