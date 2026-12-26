use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use taskflow_core::{
    InMemoryTaskStore, Priority, Task, TaskError, TaskStatus, TaskStore, TempWorkspaceGuard,
    build_summary_report, load_tasks_from_file, load_tasks_from_str,
};

#[test]
fn valid_fixture_loads_and_builds_summary() -> Result<(), TaskError> {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tasks_valid.json");
    let tasks = load_tasks_from_file(&fixture)?;
    assert_eq!(tasks.len(), 5);

    let report = build_summary_report(&tasks);
    assert_eq!(report.total, 5);
    assert_eq!(report.done_count, 1);
    assert_eq!(report.blocked_count, 1);
    assert_eq!(report.open_count, 3);
    Ok(())
}

#[test]
fn unknown_field_fixture_is_rejected_by_strict_serde() {
    let raw = r#"{
      "schema_version": 1,
      "tasks": [
        {
          "id": "TF-99",
          "title": "Unexpected field",
          "status": { "state": "todo" },
          "priority": "high",
          "estimate_mins": 10,
          "unexpected_extra": true
        }
      ]
    }"#;
    let err = load_tasks_from_str(raw).unwrap_err();
    assert!(matches!(err, TaskError::ParseJson(_)));
}

#[test]
fn raii_workspace_guard_cleans_up_temp_dir_on_drop() -> Result<(), TaskError> {
    let cleaned = Arc::new(AtomicBool::new(false));
    let created_path = {
        let guard = TempWorkspaceGuard::with_cleanup_signal(Arc::clone(&cleaned))?;
        let file = guard.write_fixture("sample.txt", "ok")?;
        assert!(file.exists());
        guard.path().to_path_buf()
    };

    assert!(cleaned.load(Ordering::SeqCst));
    assert!(!created_path.exists());
    Ok(())
}

#[test]
fn in_memory_store_enforces_unique_ids_and_transitions() -> Result<(), TaskError> {
    let mut store = InMemoryTaskStore::new();
    let task = Task::new(
        "TF-200",
        "Verify store",
        Priority::Critical,
        vec!["core".into()],
        30,
    )?;
    store.insert(task.clone())?;

    let dup = store.insert(task).unwrap_err();
    assert!(matches!(dup, TaskError::DuplicateId(id) if id == "TF-200"));

    store.update_status("TF-200", TaskStatus::InProgress)?;
    assert_eq!(
        store.get("TF-200").expect("present").status,
        TaskStatus::InProgress
    );
    Ok(())
}
