use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Serialize;

/// Single static R3 finding reported by `audit-safety` or `audit-ci`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditFinding {
    pub rule: String,
    pub message: String,
}

/// Audit a Rust file or directory for R3 safety, secret-redaction, and lint-discipline defects.
pub fn audit_safety_path(path: &Path) -> Result<Vec<AuditFinding>> {
    let files = collect_files(path, &["rs"])?;
    let mut findings = Vec::new();

    for file in files {
        let content = fs::read_to_string(&file)
            .with_context(|| format!("failed to read {}", file.display()))?;
        let name = file.display().to_string();
        let lines: Vec<&str> = content.lines().collect();

        let has_unsafe = lines.iter().any(|l| {
            let trimmed = l.trim();
            !trimmed.starts_with("//")
                && (trimmed.contains("unsafe {") || trimmed.starts_with("unsafe fn"))
        });

        if !has_unsafe && !content.contains("#![forbid(unsafe_code)]") {
            findings.push(AuditFinding {
                rule: "missing-forbid-unsafe".into(),
                message: format!(
                    "{name}: safe Rust crate/module should enforce #![forbid(unsafe_code)]"
                ),
            });
        }

        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if !trimmed.starts_with("//")
                && (trimmed.contains("unsafe {") || trimmed.starts_with("unsafe fn"))
            {
                let prev_has_safety = idx > 0 && lines[idx - 1].contains("// SAFETY:");
                let same_has_safety = trimmed.contains("// SAFETY:");
                if !prev_has_safety && !same_has_safety {
                    findings.push(AuditFinding {
                        rule: "undocumented-unsafe".into(),
                        message: format!(
                            "{name}:{}: unsafe block/fn missing preceding '// SAFETY:' invariant",
                            idx + 1
                        ),
                    });
                }
            }

            if trimmed.contains("#[allow(clippy::all)]") || trimmed.contains("#[allow(warnings)]") {
                findings.push(AuditFinding {
                    rule: "blanket-lint-allow".into(),
                    message: format!("{name}:{}: blanket lint suppression is forbidden", idx + 1),
                });
            }

            if (trimmed.contains("println!")
                || trimmed.contains("eprintln!")
                || trimmed.contains("tracing::info!"))
                && (trimmed.contains("token")
                    || trimmed.contains("secret")
                    || trimmed.contains("api_key"))
                && !trimmed.contains("[REDACTED]")
            {
                findings.push(AuditFinding {
                    rule: "secret-log-leak".into(),
                    message: format!(
                        "{name}:{}: potential secret/token printed without redaction",
                        idx + 1
                    ),
                });
            }
        }

        if content.contains("#[derive(") && content.contains("Debug") {
            let lower = content.to_ascii_lowercase();
            if lower.contains("api_token")
                || lower.contains("secret_key")
                || lower.contains("password")
            {
                findings.push(AuditFinding {
                    rule: "derived-debug-on-secret".into(),
                    message: format!("{name}: struct with credential fields must implement redacted Debug manually"),
                });
            }
        }
    }

    Ok(findings)
}

/// Audit a CI workflow or `deny.toml` file/directory for R3 supply-chain and gate defects.
pub fn audit_ci_path(path: &Path) -> Result<Vec<AuditFinding>> {
    let files = collect_files(path, &["yml", "yaml", "toml", "rs"])?;
    let mut findings = Vec::new();

    for file in files {
        let content = fs::read_to_string(&file)
            .with_context(|| format!("failed to read {}", file.display()))?;
        let name = file.display().to_string();
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");

        if ext == "yml" || ext == "yaml" {
            for (idx, line) in content.lines().enumerate() {
                if let Some(target) = extract_uses_target(line) {
                    let action_ref = target.rsplit_once('@').map(|(_, r)| r).unwrap_or("");
                    if !is_sha40(action_ref) {
                        findings.push(AuditFinding {
                            rule: "unpinned-action".into(),
                            message: format!(
                                "{name}:{}: GitHub Action '{target}' must pin a 40-char commit SHA",
                                idx + 1
                            ),
                        });
                    }
                }
                if (line.contains("cargo test")
                    || line.contains("cargo clippy")
                    || line.contains("cargo build"))
                    && !line.trim_start().starts_with('#')
                    && !line.contains("--locked")
                {
                    findings.push(AuditFinding {
                        rule: "missing-locked".into(),
                        message: format!("{name}:{}: Cargo CI command must pass --locked", idx + 1),
                    });
                }
                if line.contains("continue-on-error: true") {
                    findings.push(AuditFinding {
                        rule: "continue-on-error".into(),
                        message: format!("{name}:{}: CI gate must not mask failures with continue-on-error: true", idx + 1),
                    });
                }
            }
            if !content.contains("clippy") || !content.contains("-D warnings") {
                findings.push(AuditFinding {
                    rule: "missing-clippy-gate".into(),
                    message: format!("{name}: CI workflow missing 'clippy ... -D warnings' gate"),
                });
            }
            if !content.contains("fmt") || !content.contains("--check") {
                findings.push(AuditFinding {
                    rule: "missing-rustfmt-gate".into(),
                    message: format!("{name}: CI workflow missing 'cargo fmt --check' gate"),
                });
            }
        }

        if ext == "toml"
            && file
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.contains("deny"))
        {
            if !content.contains("unknown-registry = \"deny\"")
                || !content.contains("unknown-git = \"deny\"")
            {
                findings.push(AuditFinding {
                    rule: "permissive-sources".into(),
                    message: format!(
                        "{name}: deny.toml must deny unknown-registry and unknown-git"
                    ),
                });
            }
            if content.contains("wildcards = \"allow\"") {
                findings.push(AuditFinding {
                    rule: "wildcard-deps-allowed".into(),
                    message: format!("{name}: deny.toml must not allow wildcard dependencies"),
                });
            }
        }

        if ext == "rs" {
            let lines: Vec<&str> = content.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                if line.trim().starts_with("#[ignore") {
                    let prev_ok = idx > 0
                        && lines[idx - 1].contains("QUARANTINE(")
                        && lines[idx - 1].contains("expires:");
                    if !prev_ok && !line.contains("expires:") {
                        findings.push(AuditFinding {
                            rule: "untracked-ignore".into(),
                            message: format!("{name}:{}: #[ignore] requires preceding '// QUARANTINE(owner, expires: YYYY-MM-DD)'", idx + 1),
                        });
                    }
                }
            }
        }
    }

    Ok(findings)
}

fn collect_files(path: &Path, exts: &[&str]) -> Result<Vec<PathBuf>> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    let mut out = Vec::new();
    for entry in
        fs::read_dir(path).with_context(|| format!("failed to read dir {}", path.display()))?
    {
        let entry = entry?;
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name != "target" && !name.starts_with('.') {
                out.extend(collect_files(&p, exts)?);
            }
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| exts.contains(&e))
        {
            out.push(p);
        }
    }
    out.sort();
    Ok(out)
}

fn extract_uses_target(line: &str) -> Option<&str> {
    let trimmed = line.trim().trim_start_matches('-').trim();
    let rest = trimmed.strip_prefix("uses:")?.trim();
    let no_comment = rest.split('#').next()?.trim();
    let clean = no_comment.trim_matches(|c| c == '"' || c == '\'');
    if clean.starts_with("./") || clean.starts_with("docker://") {
        None
    } else {
        Some(clean)
    }
}

fn is_sha40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
