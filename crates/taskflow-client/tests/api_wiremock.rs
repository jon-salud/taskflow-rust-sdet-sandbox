use taskflow_client::{
    ClientError, DeterministicAsyncQueue, FakeTaskGateway, TaskGateway, TaskflowApiClient,
};
use taskflow_core::{ApiToken, Priority, Task};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn fetch_tasks_uses_local_wiremock_and_sends_bearer_token() {
    let server = MockServer::start().await;
    let body = serde_json::json!({
        "schema_version": 1,
        "tasks": [
            {
                "id": "TF-301",
                "title": "Stub API with wiremock",
                "status": { "state": "todo" },
                "priority": "high",
                "tags": ["api"],
                "estimate_mins": 20
            }
        ]
    });

    Mock::given(method("GET"))
        .and(path("/api/v1/tasks"))
        .and(header("authorization", "Bearer tf_test_token_123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;

    let token = ApiToken::new("tf_test_token_123").expect("valid token");
    let client = TaskflowApiClient::new(server.uri(), token).expect("valid client");
    let tasks = client
        .fetch_tasks()
        .await
        .expect("wiremock should return 200");

    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, "TF-301");
}

#[tokio::test]
async fn create_task_surfaces_http_422_without_panicking() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/tasks"))
        .respond_with(ResponseTemplate::new(422).set_body_string("duplicate id"))
        .mount(&server)
        .await;

    let token = ApiToken::new("tf_test_token_123").unwrap();
    let client = TaskflowApiClient::new(server.uri(), token).unwrap();
    let task = Task::new("TF-302", "Reject duplicate", Priority::Medium, vec![], 10).unwrap();

    let err = client.create_task(&task).await.unwrap_err();
    assert!(matches!(err, ClientError::HttpStatus { status: 422, .. }));
}

#[tokio::test]
async fn deterministic_async_queue_wakes_via_notify_without_sleep() {
    let queue = DeterministicAsyncQueue::new();
    let waiter = queue.clone();
    let handle = tokio::spawn(async move { waiter.pop_when_ready().await });

    queue.push("TF-NOTIFY-1").await;
    let popped = handle.await.expect("join succeeds");
    assert_eq!(popped, "TF-NOTIFY-1");
}

#[test]
fn trait_fake_gateway_tests_domain_without_http() {
    let sample = Task::new("TF-303", "Fake check", Priority::Low, vec![], 5).unwrap();
    let ok_fake = FakeTaskGateway::with_tasks(vec![sample]);
    assert_eq!(ok_fake.fetch_tasks_blocking().unwrap().len(), 1);

    let err_fake = FakeTaskGateway::failing(503);
    assert!(matches!(
        err_fake.fetch_tasks_blocking(),
        Err(ClientError::HttpStatus { status: 503, .. })
    ));
}
