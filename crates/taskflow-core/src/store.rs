use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tempfile::TempDir;

use crate::domain::{Task, TaskBatch, TaskError, TaskStatus};

/// Storage trait enabling deterministic in-memory fakes in SDET tests.
pub trait TaskStore {
    fn insert(&mut self, task: Task) -> Result<(), TaskError>;
    fn get(&self, id: &str) -> Option<&Task>;
    fn list(&self) -> Vec<&Task>;
    fn update_status(&mut self, id: &str, status: TaskStatus) -> Result<(), TaskError>;
}

/// Deterministic `BTreeMap`-backed task store ordered by `task.id`.
#[derive(Debug, Default)]
pub struct InMemoryTaskStore {
    tasks: BTreeMap<String, Task>,
}

impl InMemoryTaskStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl TaskStore for InMemoryTaskStore {
    fn insert(&mut self, task: Task) -> Result<(), TaskError> {
        if self.tasks.contains_key(&task.id) {
            return Err(TaskError::DuplicateId(task.id));
        }
        self.tasks.insert(task.id.clone(), task);
        Ok(())
    }

    fn get(&self, id: &str) -> Option<&Task> {
        self.tasks.get(id)
    }

    fn list(&self) -> Vec<&Task> {
        self.tasks.values().collect()
    }

    fn update_status(&mut self, id: &str, status: TaskStatus) -> Result<(), TaskError> {
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| TaskError::NotFound(id.to_string()))?;
        task.transition_to(status)
    }
}

/// Deserialize and validate a `TaskBatch` JSON string with strict unknown-field checks.
pub fn load_tasks_from_str(json: &str) -> Result<Vec<Task>, TaskError> {
    let batch: TaskBatch = serde_json::from_str(json)?;
    Ok(batch.tasks)
}

/// Read and validate a `TaskBatch` JSON file from disk.
pub fn load_tasks_from_file(path: &Path) -> Result<Vec<Task>, TaskError> {
    let contents = std::fs::read_to_string(path)?;
    load_tasks_from_str(&contents)
}

/// RAII temporary workspace directory that cleans up on drop and flips a verification flag.
pub struct TempWorkspaceGuard {
    dir: TempDir,
    cleaned_flag: Option<Arc<AtomicBool>>,
}

impl TempWorkspaceGuard {
    pub fn new() -> Result<Self, TaskError> {
        Ok(Self {
            dir: TempDir::new()?,
            cleaned_flag: None,
        })
    }

    pub fn with_cleanup_signal(cleaned_flag: Arc<AtomicBool>) -> Result<Self, TaskError> {
        Ok(Self {
            dir: TempDir::new()?,
            cleaned_flag: Some(cleaned_flag),
        })
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn write_fixture(&self, rel_name: &str, content: &str) -> Result<PathBuf, TaskError> {
        let dest = self.dir.path().join(rel_name);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, content)?;
        Ok(dest)
    }
}

impl Drop for TempWorkspaceGuard {
    fn drop(&mut self) {
        if let Some(flag) = &self.cleaned_flag {
            flag.store(true, Ordering::SeqCst);
        }
    }
}
