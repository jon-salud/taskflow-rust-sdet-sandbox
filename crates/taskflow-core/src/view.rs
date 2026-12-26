use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::{Priority, Task, TaskStatus};

/// Borrow each task title as `&str` without cloning `String` heap buffers.
///
/// ```
/// use taskflow_core::{Priority, Task, summarize_titles};
///
/// let tasks = vec![
///     Task::new("TF-1", "Check lockfile", Priority::High, vec![], 10).unwrap(),
///     Task::new("TF-2", "Run clippy", Priority::Medium, vec![], 5).unwrap(),
/// ];
/// assert_eq!(summarize_titles(&tasks), vec!["Check lockfile", "Run clippy"]);
/// ```
pub fn summarize_titles(tasks: &[Task]) -> Vec<&str> {
    tasks.iter().map(|t| t.title.as_str()).collect()
}

/// Borrow tasks matching `tag` with an explicit shared input lifetime.
pub fn find_by_tag<'a>(tasks: &'a [Task], tag: &str) -> Vec<&'a Task> {
    tasks
        .iter()
        .filter(|task| task.tags.iter().any(|candidate| candidate == tag))
        .collect()
}

/// Return the longer of two borrowed string slices.
pub fn longest_title<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

/// Deterministic summary snapshot structure used by CLI `summary` and `insta` tests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskSummaryReport {
    pub total: usize,
    pub open_count: usize,
    pub blocked_count: usize,
    pub done_count: usize,
    pub total_estimate_mins: u32,
    pub by_priority: BTreeMap<Priority, usize>,
    pub titles: Vec<String>,
}

/// Aggregate deterministic summary counts using iterator chains and `BTreeMap`.
pub fn build_summary_report(tasks: &[Task]) -> TaskSummaryReport {
    let mut open_count = 0usize;
    let mut blocked_count = 0usize;
    let mut done_count = 0usize;
    let mut total_estimate_mins = 0u32;
    let mut by_priority: BTreeMap<Priority, usize> = BTreeMap::new();

    for task in tasks {
        match task.status {
            TaskStatus::Todo | TaskStatus::InProgress => open_count += 1,
            TaskStatus::Blocked { .. } => blocked_count += 1,
            TaskStatus::Done => done_count += 1,
        }
        total_estimate_mins = total_estimate_mins.saturating_add(task.estimate_mins);
        *by_priority.entry(task.priority).or_insert(0) += 1;
    }

    let titles = tasks.iter().map(|t| t.title.clone()).collect();

    TaskSummaryReport {
        total: tasks.len(),
        open_count,
        blocked_count,
        done_count,
        total_estimate_mins,
        by_priority,
        titles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_by_tag_borrows_without_cloning() {
        let tasks = vec![
            Task::new("TF-1", "Check MSRV", Priority::High, vec!["ci".into()], 10).unwrap(),
            Task::new(
                "TF-2",
                "Add proptest",
                Priority::Medium,
                vec!["tests".into()],
                20,
            )
            .unwrap(),
        ];
        let ci_tasks = find_by_tag(&tasks, "ci");
        assert_eq!(ci_tasks.len(), 1);
        assert_eq!(ci_tasks[0].id, "TF-1");
        assert_eq!(longest_title("short", "longer-title"), "longer-title");
    }
}
