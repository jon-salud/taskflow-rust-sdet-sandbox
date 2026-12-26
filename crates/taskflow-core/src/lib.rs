#![forbid(unsafe_code)]
//! Core domain models, borrow-safe helpers, RAII test fixtures, and secret-safe wrappers
//! for the TaskFlow Rust SDET sandbox.

pub mod domain;
pub mod secrets;
pub mod store;
pub mod view;

pub use domain::{Priority, Task, TaskBatch, TaskError, TaskStatus};
pub use secrets::{ApiToken, CredentialBundle};
pub use store::{
    InMemoryTaskStore, TaskStore, TempWorkspaceGuard, load_tasks_from_file, load_tasks_from_str,
};
pub use view::{
    TaskSummaryReport, build_summary_report, find_by_tag, longest_title, summarize_titles,
};
