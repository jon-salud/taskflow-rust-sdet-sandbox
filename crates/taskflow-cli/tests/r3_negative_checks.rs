use std::path::PathBuf;

use taskflow_cli::audit::{audit_ci_path, audit_safety_path};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn broken_r3_safety_fixture_is_caught() {
    let findings = audit_safety_path(&repo_root().join("fixtures/b4_unsafe_secret_broken.rs"))
        .expect("audit should read fixture");
    let rules: Vec<&str> = findings.iter().map(|f| f.rule.as_str()).collect();
    assert!(
        rules.contains(&"undocumented-unsafe"),
        "expected undocumented-unsafe, got {rules:?}"
    );
    assert!(
        rules.contains(&"derived-debug-on-secret"),
        "expected derived-debug-on-secret, got {rules:?}"
    );
    assert!(
        rules.contains(&"secret-log-leak"),
        "expected secret-log-leak, got {rules:?}"
    );
}

#[test]
fn clean_r3_safety_solution_passes() {
    let findings =
        audit_safety_path(&repo_root().join("fixtures/solutions/b4_unsafe_secret_clean.rs"))
            .expect("audit should read solution");
    assert!(findings.is_empty(), "expected 0 findings, got {findings:?}");
}

#[test]
fn broken_r3_ci_and_deny_fixtures_are_caught() {
    let ci_findings = audit_ci_path(&repo_root().join("fixtures/b5_ci_broken.yml"))
        .expect("audit should read ci fixture");
    let ci_rules: Vec<&str> = ci_findings.iter().map(|f| f.rule.as_str()).collect();
    assert!(ci_rules.contains(&"unpinned-action"), "got {ci_rules:?}");
    assert!(ci_rules.contains(&"missing-locked"), "got {ci_rules:?}");
    assert!(ci_rules.contains(&"continue-on-error"), "got {ci_rules:?}");
    assert!(
        ci_rules.contains(&"missing-clippy-gate"),
        "got {ci_rules:?}"
    );

    let deny_findings = audit_ci_path(&repo_root().join("fixtures/b5_deny_broken.toml"))
        .expect("audit should read deny fixture");
    let deny_rules: Vec<&str> = deny_findings.iter().map(|f| f.rule.as_str()).collect();
    assert!(
        deny_rules.contains(&"permissive-sources"),
        "got {deny_rules:?}"
    );
    assert!(
        deny_rules.contains(&"wildcard-deps-allowed"),
        "got {deny_rules:?}"
    );
}

#[test]
fn clean_r3_ci_and_deny_solutions_pass() {
    let ci_findings = audit_ci_path(&repo_root().join("fixtures/solutions/b5_ci_clean.yml"))
        .expect("audit should read ci solution");
    assert!(
        ci_findings.is_empty(),
        "expected 0 findings, got {ci_findings:?}"
    );

    let deny_findings = audit_ci_path(&repo_root().join("fixtures/solutions/b5_deny_clean.toml"))
        .expect("audit should read deny solution");
    assert!(
        deny_findings.is_empty(),
        "expected 0 findings, got {deny_findings:?}"
    );
}
