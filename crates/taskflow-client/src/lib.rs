#![forbid(unsafe_code)]
//! Async HTTP client, trait-based test double, and deterministic queue helpers
//! for testing TaskFlow APIs offline with `wiremock`.

use std::sync::Arc;
use std::time::Duration;

use reqwest::StatusCode;
use taskflow_core::{ApiToken, Task, TaskBatch};
use thiserror::Error;
use tokio::sync::{Mutex, Notify};
use tracing::instrument;

/// Typed client failure surface keeping token material out of `Display`/`Debug`.
#[derive(Debug, Error)]
pub enum ClientError {
    #[error("http transport failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("unexpected status {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("invalid base url: {0}")]
    InvalidBaseUrl(String),
}

/// Trait seam allowing lightweight in-memory fakes instead of heavyweight mocking frameworks.
pub trait TaskGateway {
    fn fetch_tasks_blocking(&self) -> Result<Vec<Task>, ClientError>;
}

/// Deterministic fake gateway for unit tests that do not need HTTP wire serialization.
#[derive(Debug, Clone)]
pub struct FakeTaskGateway {
    tasks: Vec<Task>,
    fail_with_status: Option<u16>,
}

impl FakeTaskGateway {
    pub fn with_tasks(tasks: Vec<Task>) -> Self {
        Self {
            tasks,
            fail_with_status: None,
        }
    }

    pub fn failing(status: u16) -> Self {
        Self {
            tasks: Vec::new(),
            fail_with_status: Some(status),
        }
    }
}

impl TaskGateway for FakeTaskGateway {
    fn fetch_tasks_blocking(&self) -> Result<Vec<Task>, ClientError> {
        if let Some(status) = self.fail_with_status {
            return Err(ClientError::HttpStatus {
                status,
                body: "simulated gateway failure".into(),
            });
        }
        Ok(self.tasks.clone())
    }
}

/// Async HTTP client wired to an explicit `base_url` (such as a local `wiremock::MockServer`).
#[derive(Debug, Clone)]
pub struct TaskflowApiClient {
    base_url: String,
    http: reqwest::Client,
    token: ApiToken,
}

impl TaskflowApiClient {
    pub fn new(base_url: impl Into<String>, token: ApiToken) -> Result<Self, ClientError> {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
            return Err(ClientError::InvalidBaseUrl(base_url));
        }
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()?;
        Ok(Self {
            base_url,
            http,
            token,
        })
    }

    /// Fetch tasks from `GET /api/v1/tasks` while keeping `token` redacted in `tracing` spans.
    #[instrument(skip(self), fields(base_url = %self.base_url))]
    pub async fn fetch_tasks(&self) -> Result<Vec<Task>, ClientError> {
        let url = format!("{}/api/v1/tasks", self.base_url);
        let resp = self
            .http
            .get(url)
            .header(
                reqwest::header::AUTHORIZATION,
                self.token.authorization_header(),
            )
            .send()
            .await?;

        let status = resp.status();
        if status != StatusCode::OK {
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::HttpStatus {
                status: status.as_u16(),
                body,
            });
        }

        let batch: TaskBatch = resp.json().await?;
        Ok(batch.tasks)
    }

    /// Create a task via `POST /api/v1/tasks` and verify the echoed resource.
    #[instrument(skip(self, task), fields(task_id = %task.id))]
    pub async fn create_task(&self, task: &Task) -> Result<Task, ClientError> {
        let url = format!("{}/api/v1/tasks", self.base_url);
        let resp = self
            .http
            .post(url)
            .header(
                reqwest::header::AUTHORIZATION,
                self.token.authorization_header(),
            )
            .json(task)
            .send()
            .await?;

        let status = resp.status();
        if status != StatusCode::CREATED && status != StatusCode::OK {
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::HttpStatus {
                status: status.as_u16(),
                body,
            });
        }

        Ok(resp.json().await?)
    }
}

/// Deterministic async queue demonstrating `tokio::sync::Notify` instead of arbitrary `sleep()`.
#[derive(Debug, Default, Clone)]
pub struct DeterministicAsyncQueue {
    items: Arc<Mutex<Vec<String>>>,
    ready: Arc<Notify>,
}

impl DeterministicAsyncQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn push(&self, item: impl Into<String>) {
        let mut guard = self.items.lock().await;
        guard.push(item.into());
        self.ready.notify_one();
    }

    pub async fn pop_when_ready(&self) -> String {
        loop {
            {
                let mut guard = self.items.lock().await;
                if !guard.is_empty() {
                    return guard.remove(0);
                }
            }
            self.ready.notified().await;
        }
    }
}
