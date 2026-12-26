use std::path::PathBuf;

use insta::assert_json_snapshot;
use taskflow_core::{build_summary_report, load_tasks_from_file};

#[test]
fn valid_fixture_summary_matches_snapshot() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tasks_valid.json");
    let tasks = load_tasks_from_file(&fixture).expect("valid fixture should load");
    let report = build_summary_report(&tasks);
    assert_json_snapshot!("valid_fixture_summary", report);
}
