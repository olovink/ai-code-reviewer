use std::sync::Arc;

use axum::{
    Router,
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};

use ai_code_reviewer::{
    ai::{AiClient, AiConfig},
    analyzer::analyze_code,
    schemas::{CodeIssue, CodeReviewRequest, CodeReviewResponse, ErrorResponse},
};

#[tokio::main]
async fn main() {
    let address: String = "127.0.0.1:8080".to_string();
    let ai_client = Arc::new(AiClient::new(AiConfig::from_env()));

    let app = Router::new()
        .route("/", get(root))
        .route("/review", post(review_code))
        .route("/review/ai", post(review_code_ai))
        .with_state(ai_client);

    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();

    println!("Server listened at {}", address);

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Ai Code Reviewer API is running"
}

async fn review_code(Json(request): Json<CodeReviewRequest>) -> Json<CodeReviewResponse> {
    let issues: Vec<CodeIssue> = analyze_code(&request.code);

    let response = CodeReviewResponse {
        status: "success".to_string(),
        total_issues: issues.len(),
        issues,
    };

    Json(response)
}

async fn review_code_ai(
    State(ai_client): State<Arc<AiClient>>,
    Json(request): Json<CodeReviewRequest>,
) -> Response {
    match ai_client.review_code(&request.code).await {
        Ok(issues) => Json(CodeReviewResponse {
            status: "success".to_string(),
            total_issues: issues.len(),
            issues,
        })
        .into_response(),
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(ErrorResponse {
                status: "error".to_string(),
                message: error.to_string(),
            }),
        )
            .into_response(),
    }
}
