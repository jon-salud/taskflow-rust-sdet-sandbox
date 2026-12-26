use std::process::Command;

struct CheckSpec {
    label: &'static str,
    cmd: &'static str,
    args: &'static [&'static str],
    required: bool,
}

const CHECKS: &[CheckSpec] = &[
    CheckSpec {
        label: "rustc",
        cmd: "rustc",
        args: &["--version"],
        required: true,
    },
    CheckSpec {
        label: "cargo",
        cmd: "cargo",
        args: &["--version"],
        required: true,
    },
    CheckSpec {
        label: "clippy",
        cmd: "cargo",
        args: &["clippy", "--version"],
        required: true,
    },
    CheckSpec {
        label: "rustfmt",
        cmd: "cargo",
        args: &["fmt", "--version"],
        required: true,
    },
    CheckSpec {
        label: "git",
        cmd: "git",
        args: &["--version"],
        required: true,
    },
    CheckSpec {
        label: "cargo-nextest (optional)",
        cmd: "cargo",
        args: &["nextest", "--version"],
        required: false,
    },
    CheckSpec {
        label: "cargo-insta (optional)",
        cmd: "cargo",
        args: &["insta", "--version"],
        required: false,
    },
    CheckSpec {
        label: "cargo-audit (optional)",
        cmd: "cargo",
        args: &["audit", "--version"],
        required: false,
    },
    CheckSpec {
        label: "cargo-deny (optional)",
        cmd: "cargo",
        args: &["deny", "--version"],
        required: false,
    },
    CheckSpec {
        label: "cargo-llvm-cov (optional)",
        cmd: "cargo",
        args: &["llvm-cov", "--version"],
        required: false,
    },
];

/// Run required and optional toolchain checks, returning 0 on success or 1 on missing required tools.
pub fn run_doctor() -> i32 {
    let mut required_failed = false;
    println!("TaskFlow Rust SDET Sandbox Doctor");
    println!("----------------------------------");

    for spec in CHECKS {
        match probe(spec.cmd, spec.args) {
            Some(version) => {
                let tag = if spec.required { "[PASS]" } else { "[OK]  " };
                println!("{tag} {:<26} {version}", spec.label);
            }
            None if spec.required => {
                required_failed = true;
                println!("[FAIL] {:<26} missing required tool", spec.label);
            }
            None => {
                println!(
                    "[WARN] {:<26} not installed (optional for core labs)",
                    spec.label
                );
            }
        }
    }

    if required_failed {
        eprintln!(
            "\nDoctor failed: install required Rust/Git tools or switch to GitHub Codespaces."
        );
        1
    } else {
        println!("\nDoctor passed: required Rust toolchain ready.");
        0
    }
}

fn probe(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if line.is_empty() {
        Some("available".to_string())
    } else {
        Some(line)
    }
}
