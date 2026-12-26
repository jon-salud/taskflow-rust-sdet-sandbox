#![forbid(unsafe_code)]
//! CLI runner, toolchain doctor, and R3 static safety/CI auditors for TaskFlow.

pub mod audit;
pub mod doctor;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use taskflow_core::{build_summary_report, load_tasks_from_file};

/// Parse arguments and execute a `taskflow` subcommand, returning the exit code.
pub fn run_cli(args: &[String]) -> Result<i32> {
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Ok(2);
    };

    match cmd {
        "--help" | "-h" | "help" => {
            print_usage();
            Ok(0)
        }
        "doctor" => Ok(doctor::run_doctor()),
        "validate" => {
            let file = require_flag(args, "--file")?;
            let tasks = load_tasks_from_file(&file)
                .with_context(|| format!("validation failed for {}", file.display()))?;
            println!("VALID: {} ({} task(s))", file.display(), tasks.len());
            Ok(0)
        }
        "summary" => {
            let file = require_flag(args, "--file")?;
            let format = optional_flag(args, "--format").unwrap_or_else(|| "text".into());
            let tasks = load_tasks_from_file(&file)
                .with_context(|| format!("failed to load {}", file.display()))?;
            let report = build_summary_report(&tasks);
            match format.as_str() {
                "json" => {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                }
                "text" => {
                    println!(
                        "TaskFlow Summary: total={} open={} blocked={} done={} est={}m",
                        report.total,
                        report.open_count,
                        report.blocked_count,
                        report.done_count,
                        report.total_estimate_mins
                    );
                }
                other => bail!("unsupported --format '{other}' (expected text or json)"),
            }
            Ok(0)
        }
        "audit-safety" => {
            let target = require_flag(args, "--path")?;
            let findings = audit::audit_safety_path(&target)?;
            if findings.is_empty() {
                println!("PASS audit-safety: {} (0 finding(s))", target.display());
                Ok(0)
            } else {
                for f in &findings {
                    eprintln!("FAIL [{}]: {}", f.rule, f.message);
                }
                Ok(1)
            }
        }
        "audit-ci" => {
            let target = require_flag(args, "--path")?;
            let findings = audit::audit_ci_path(&target)?;
            if findings.is_empty() {
                println!("PASS audit-ci: {} (0 finding(s))", target.display());
                Ok(0)
            } else {
                for f in &findings {
                    eprintln!("FAIL [{}]: {}", f.rule, f.message);
                }
                Ok(1)
            }
        }
        unknown => {
            eprintln!("Unknown subcommand: {unknown}");
            print_usage();
            Ok(2)
        }
    }
}

fn require_flag(args: &[String], flag: &str) -> Result<PathBuf> {
    let Some(pos) = args.iter().position(|a| a == flag) else {
        bail!("missing required flag {flag}");
    };
    let Some(val) = args.get(pos + 1) else {
        bail!("missing value for {flag}");
    };
    Ok(PathBuf::from(val))
}

fn optional_flag(args: &[String], flag: &str) -> Option<String> {
    let pos = args.iter().position(|a| a == flag)?;
    args.get(pos + 1).cloned()
}

fn print_usage() {
    println!(
        "taskflow CLI\n\
         Subcommands:\n  \
           doctor\n  \
           validate --file <path>\n  \
           summary --file <path> [--format text|json]\n  \
           audit-safety --path <file-or-dir>\n  \
           audit-ci --path <file-or-dir>"
    );
}

/// Helper used by tests and external callers to check a single path quickly.
pub fn validate_file(path: &Path) -> Result<usize> {
    Ok(load_tasks_from_file(path)?.len())
}
