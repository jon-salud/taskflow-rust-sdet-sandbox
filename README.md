# TaskFlow Rust SDET Sandbox

## Training Setup

This sandbox supports the **Rust Programming for SDETs** course (`https://learn.jonsalud.net/rust-sdet/`). GitHub Codespaces runs on a **free GitHub account; no paid cloud account or credit card is required.**

### Option 1: GitHub Codespaces (Recommended for zero local setup)
1. Sign in to GitHub (free account at `https://github.com/signup`).
2. Click **Use this template** -> **Create a new repository**.
3. Open your new repository and click **Code** -> **Codespaces** -> **Create codespace on main**.
4. Run the preflight check in the integrated terminal:
   ```sh
   bash scripts/doctor.sh
   cargo test --workspace --all-targets --locked
   ```

### Option 2: Local Setup (macOS / Linux / Windows PowerShell)
Install **Git** and **Rust stable (`>= 1.88`)** via `rustup` first:
- **macOS:**
  ```sh
  xcode-select --install
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  rustup component add rustfmt clippy
  ```
- **Windows (PowerShell):** Install Git and MSVC C++ Build Tools, then `rustup-init.exe` (`https://rust-lang.github.io/rustup/`):
  ```powershell
  winget install --id Git.Git -e
  winget install --id Rustlang.Rustup -e
  rustup component add rustfmt clippy
  ```
- **Linux (Ubuntu/Debian):**
  ```sh
  sudo apt update && sudo apt install -y git build-essential pkg-config
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  rustup component add rustfmt clippy
  ```

Clone your template copy and verify the workspace:
- **macOS / Linux:**
  ```sh
  bash scripts/doctor.sh
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --all-targets --locked
  ```
- **Windows (PowerShell):**
  ```powershell
  .\scripts\doctor.ps1
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --all-targets --locked
  ```

### If `doctor` Fails
- If any `[FAIL]` line appears for `rustc`, `cargo`, `clippy`, `rustfmt`, or `git`, **stop here**. Run `rustup update stable` and `rustup component add rustfmt clippy` (or switch to GitHub Codespaces) before continuing.
- `[WARN]` lines for optional tools (`cargo-nextest`, `cargo-insta`, `cargo-audit`, `cargo-deny`, `cargo-llvm-cov`) are safe to ignore for Track A and core Track B labs. Install them when needed in B2/B3/B5.

## Workspace Layout

- `crates/taskflow-core/`: Domain models (`Task`, `TaskStatus`, `Priority`), borrow-safe helpers, `serde` fixture parsing, RAII `TempWorkspaceGuard`, `ApiToken`/`CredentialBundle` redaction, `proptest`, `insta`, and `criterion` benchmarks.
- `crates/taskflow-client/`: Async `reqwest` client, `wiremock` offline HTTP tests, trait fakes (`TaskGateway`), `tracing`, and `tokio::sync::Notify` queue.
- `crates/taskflow-cli/`: `taskflow` binary (`doctor`, `validate`, `summary`, `audit-safety`, `audit-ci`), `assert_cmd` CLI tests, and automated R3 negative checks.
- `fixtures/` & `fixtures/solutions/`: Protected lab fixtures (never edit `fixtures/` in place; copy files into `work/`).

## Self-Verification Checks

Always copy broken fixtures into `work/` (gitignored) instead of editing `fixtures/` in place so CI keeps verifying that broken fixtures fail:
- Broken R3 fixtures (expected to exit non-zero):
  ```sh
  cargo run --locked -p taskflow-cli -- audit-safety --path fixtures/b4_unsafe_secret_broken.rs
  cargo run --locked -p taskflow-cli -- audit-ci --path fixtures/b5_ci_broken.yml
  ```
- Reference solutions (expected to pass):
  ```sh
  cargo run --locked -p taskflow-cli -- audit-safety --path fixtures/solutions/b4_unsafe_secret_clean.rs
  cargo run --locked -p taskflow-cli -- audit-ci --path fixtures/solutions/b5_ci_clean.yml
  ```

*Notice:* Automated Pathway A self-checks are **non-certifying** for R3 modules (`B4`, `B5`, `B6`). Human observation (`observed_reps_min: 1`) is required for formal sign-off (see the course `PLAN.md`).
