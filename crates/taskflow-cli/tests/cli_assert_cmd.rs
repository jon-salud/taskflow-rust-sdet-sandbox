use std::path::PathBuf;

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn validate_accepts_valid_fixture_and_rejects_invalid_schema() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

    cargo_bin_cmd!("taskflow")
        .args(["validate", "--file"])
        .arg(root.join("fixtures/tasks_valid.json"))
        .assert()
        .success()
        .stdout(predicate::str::contains("VALID:").and(predicate::str::contains("5 task(s)")));

    cargo_bin_cmd!("taskflow")
        .args(["validate", "--file"])
        .arg(root.join("fixtures/tasks_invalid_schema.json"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("unknown field"));
}

#[test]
fn summary_outputs_json_and_text_modes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

    cargo_bin_cmd!("taskflow")
        .args(["summary", "--file"])
        .arg(root.join("fixtures/tasks_valid.json"))
        .args(["--format", "text"])
        .assert()
        .success()
        .stdout(predicate::str::contains("total=5 open=3 blocked=1 done=1"));

    cargo_bin_cmd!("taskflow")
        .args(["summary", "--file"])
        .arg(root.join("fixtures/tasks_valid.json"))
        .args(["--format", "json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"total\": 5"));
}

#[test]
fn doctor_command_exits_zero_with_toolchain_ready() {
    cargo_bin_cmd!("taskflow")
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Doctor passed"));
}
