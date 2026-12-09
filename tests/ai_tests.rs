use ai_code_reviewer::ai::{AiClient, AiConfig, AiError};
use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde_json::{Value, json};

async fn mock_completion(State(content): State<String>) -> Json<Value> {
    Json(json!({
        "choices": [{
            "message": { "role": "assistant", "content": content }
        }]
    }))
}

async fn unauthorized() -> (StatusCode, &'static str) {
    (StatusCode::UNAUTHORIZED, "invalid api key")
}

async fn spawn_mock(content: &str) -> String {
    let app = Router::new()
        .route("/v1/chat/completions", post(mock_completion))
        .with_state(content.to_string());

    spawn(app).await
}

async fn spawn(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    format!("http://{address}/v1/")
}

fn client(base_url: String) -> AiClient {
    AiClient::new(AiConfig {
        api_key: None,
        base_url,
        model: "test-model".to_string(),
    })
}

#[tokio::test]
async fn reviews_code_through_chat_completions() {
    let content = r#"{"issues": [{"line": 2, "severity": "warning", "message": "Division by zero", "suggestion": "Check the divisor"}]}"#;
    let client = client(spawn_mock(content).await);

    let issues = client
        .review_code("fn main() {\n    let x = 1 / 0;\n}")
        .await
        .unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].line, 2);
    assert_eq!(issues[0].serenity, "warning");
    assert_eq!(issues[0].message, "Division by zero");
    assert_eq!(issues[0].suggestion, "Check the divisor");
}

#[tokio::test]
async fn accepts_json_wrapped_in_markdown() {
    let content = "```json\n{\"issues\": [{\"line\": 1, \"severity\": \"info\", \"message\": \"Note\", \"suggestion\": \"Rename it\"}]}\n```";
    let client = client(spawn_mock(content).await);

    let issues = client.review_code("fn main() {}").await.unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].serenity, "info");
    assert_eq!(issues[0].message, "Note");
}

#[tokio::test]
async fn clamps_out_of_range_line_numbers() {
    let content = r#"{"issues": [{"line": 999, "severity": "error", "message": "Boom", "suggestion": "Fix"}]}"#;
    let client = client(spawn_mock(content).await);

    let issues = client.review_code("fn main() {}").await.unwrap();

    assert_eq!(issues[0].line, 1);
}

#[tokio::test]
async fn fails_on_non_json_model_output() {
    let client = client(spawn_mock("I think the code is fine").await);

    let error = client.review_code("fn main() {}").await.unwrap_err();

    assert!(matches!(error, AiError::InvalidResponse(_)));
}

#[tokio::test]
async fn surfaces_provider_errors() {
    let app = Router::new().route("/v1/chat/completions", post(unauthorized));
    let client = client(spawn(app).await);

    let error = client.review_code("fn main() {}").await.unwrap_err();

    match error {
        AiError::Api { status, message } => {
            assert_eq!(status, 401);
            assert!(message.contains("invalid api key"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[tokio::test]
async fn skips_empty_code_without_calling_the_api() {
    let client = client("http://127.0.0.1:1/v1".to_string());

    let issues = client.review_code("   ").await.unwrap();

    assert!(issues.is_empty());
}
