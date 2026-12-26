use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Task urgency level ordered from lowest to highest priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

/// Lifecycle state for a TaskFlow work item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Blocked { reason: String },
    Done,
}

/// Domain record for a single TaskFlow item.
///
/// Uses `deny_unknown_fields` so strict contract tests fail immediately on drift.
///
/// ```
/// use taskflow_core::{Priority, Task, TaskStatus};
///
/// let mut task = Task::new("TF-1", "Write borrow-safe helper", Priority::High, vec!["rust".into()], 25)
///     .expect("valid task");
/// task.transition_to(TaskStatus::InProgress).expect("valid transition");
/// assert_eq!(task.status, TaskStatus::InProgress);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    pub priority: Priority,
    #[serde(default)]
    pub tags: Vec<String>,
    pub estimate_mins: u32,
}

/// Root JSON envelope used in `fixtures/tasks_valid.json` and CLI commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskBatch {
    pub schema_version: u32,
    pub tasks: Vec<Task>,
}

/// Typed library error enum for TaskFlow core operations.
#[derive(Debug, Error)]
pub enum TaskError {
    #[error("task id cannot be empty")]
    EmptyId,
    #[error("task title cannot be empty")]
    EmptyTitle,
    #[error("blocked task requires a non-empty reason")]
    EmptyBlockReason,
    #[error("duplicate task id: {0}")]
    DuplicateId(String),
    #[error("task not found: {0}")]
    NotFound(String),
    #[error("invalid transition from {from} to {to}")]
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json parse error: {0}")]
    ParseJson(#[from] serde_json::Error),
}

impl TaskStatus {
    /// Short label for diagnostics and error formatting.
    pub fn label(&self) -> &'static str {
        match self {
            TaskStatus::Todo => "todo",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::Blocked { .. } => "blocked",
            TaskStatus::Done => "done",
        }
    }
}

impl Task {
    /// Construct a validated `Task` starting in [`TaskStatus::Todo`].
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        priority: Priority,
        tags: Vec<String>,
        estimate_mins: u32,
    ) -> Result<Self, TaskError> {
        let id = id.into();
        let title = title.into();
        if id.trim().is_empty() {
            return Err(TaskError::EmptyId);
        }
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        Ok(Self {
            id,
            title,
            status: TaskStatus::Todo,
            priority,
            tags,
            estimate_mins,
        })
    }

    /// Validate and apply an explicit lifecycle state transition using exhaustive `match`.
    pub fn transition_to(&mut self, next: TaskStatus) -> Result<(), TaskError> {
        if let TaskStatus::Blocked { ref reason } = next
            && reason.trim().is_empty()
        {
            return Err(TaskError::EmptyBlockReason);
        }

        let valid = match (&self.status, &next) {
            (TaskStatus::Todo, TaskStatus::InProgress | TaskStatus::Blocked { .. }) => true,
            (TaskStatus::InProgress, TaskStatus::Blocked { .. } | TaskStatus::Done) => true,
            (TaskStatus::Blocked { .. }, TaskStatus::InProgress | TaskStatus::Todo) => true,
            (TaskStatus::Done, TaskStatus::Done) => true,
            (
                TaskStatus::Todo
                | TaskStatus::InProgress
                | TaskStatus::Blocked { .. }
                | TaskStatus::Done,
                _,
            ) => false,
        };

        if !valid {
            return Err(TaskError::InvalidTransition {
                from: self.status.label(),
                to: next.label(),
            });
        }
        self.status = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_transitions_succeed_and_reopening_done_fails() -> Result<(), TaskError> {
        let mut task = Task::new("TF-10", "Add unit tests", Priority::Medium, vec![], 15)?;
        task.transition_to(TaskStatus::InProgress)?;
        task.transition_to(TaskStatus::Done)?;

        let err = task
            .transition_to(TaskStatus::Todo)
            .expect_err("reopening done task must be rejected");
        assert!(matches!(
            err,
            TaskError::InvalidTransition {
                from: "done",
                to: "todo"
            }
        ));
        Ok(())
    }

    #[test]
    fn empty_title_returns_typed_error() {
        let err = Task::new("TF-11", "   ", Priority::Low, vec![], 5).unwrap_err();
        assert!(matches!(err, TaskError::EmptyTitle));
    }
}
