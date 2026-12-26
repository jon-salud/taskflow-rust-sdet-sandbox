#!/usr/bin/env bash
set -euo pipefail

required_failed=0

echo "TaskFlow Rust SDET Sandbox Doctor (macOS/Linux)"
echo "-------------------------------------------------"

check_required() {
  local label="$1"
  shift
  if out=$("$@" 2>/dev/null); then
    printf '[PASS] %-26s %s\n' "$label" "$(printf '%s\n' "$out" | head -n 1)"
  else
    printf '[FAIL] %-26s missing required tool\n' "$label"
    required_failed=1
  fi
}

check_optional() {
  local label="$1"
  shift
  if out=$("$@" 2>/dev/null); then
    printf '[OK]   %-26s %s\n' "$label" "$(printf '%s\n' "$out" | head -n 1)"
  else
    printf '[WARN] %-26s not installed (optional for core labs)\n' "$label"
  fi
}

check_required "rustc" rustc --version
check_required "cargo" cargo --version
check_required "clippy" cargo clippy --version
check_required "rustfmt" cargo fmt --version
check_required "git" git --version

check_optional "cargo-nextest (optional)" cargo nextest --version
check_optional "cargo-insta (optional)" cargo insta --version
check_optional "cargo-audit (optional)" cargo audit --version
check_optional "cargo-deny (optional)" cargo deny --version
check_optional "cargo-llvm-cov (optional)" cargo llvm-cov --version

if [ "$required_failed" -ne 0 ]; then
  echo ""
  echo "Doctor failed: install required Rust (rustup) and Git tools, or switch to GitHub Codespaces."
  exit 1
fi

echo ""
echo "Doctor passed: required Rust toolchain ready."
