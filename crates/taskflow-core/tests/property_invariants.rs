use proptest::prelude::*;
use taskflow_core::{Priority, Task, TaskStatus, build_summary_report, summarize_titles};

fn priority_strategy() -> impl Strategy<Value = Priority> {
    prop_oneof![
        Just(Priority::Low),
        Just(Priority::Medium),
        Just(Priority::High),
        Just(Priority::Critical),
    ]
}

fn status_strategy() -> impl Strategy<Value = TaskStatus> {
    prop_oneof![
        Just(TaskStatus::Todo),
        Just(TaskStatus::InProgress),
        "[a-z]{3,12}".prop_map(|reason| TaskStatus::Blocked { reason }),
        Just(TaskStatus::Done),
    ]
}

proptest! {
    #[test]
    fn summary_counts_always_partition_total(
        items in prop::collection::vec(("[A-Z]{2}-[0-9]{1,3}", "[a-zA-Z ]{3,24}", priority_strategy(), status_strategy(), 1u32..120u32), 0..25)
    ) {
        let tasks: Vec<Task> = items
            .into_iter()
            .filter_map(|(id, title, priority, status, mins)| {
                let mut task = Task::new(id, title, priority, vec!["prop".into()], mins).ok()?;
                task.status = status;
                Some(task)
            })
            .collect();

        let report = build_summary_report(&tasks);
        prop_assert_eq!(report.total, tasks.len());
        prop_assert_eq!(report.open_count + report.blocked_count + report.done_count, report.total);
        prop_assert_eq!(summarize_titles(&tasks).len(), tasks.len());
    }
}
