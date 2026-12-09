mod analyzer;
mod schemas;

use axum::{
    extract::Json,
    routing::{get, post},
    Router
};

use analyzer::analyze_code;
use schemas::{CodeReviewRequest, CodeReviewResponse};
use crate::schemas::CodeIssue;

#[tokio::main]
async fn main() {

    let address: String = "127.0.0.1:8080".to_string();

    let app = Router::new()
        .route("/", get(root))
        .route("/review", post(review_code));

    let listener = tokio::net::TcpListener::bind(&address)
        .await.unwrap();

    println!("Server listened at {}", &address);

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Ai Code Reviewer API is running"
}

async fn review_code(
    Json(request): Json<CodeReviewRequest>
) -> Json<CodeReviewResponse> {
    let issues: Vec<CodeIssue> = analyze_code(&request.code);

    let response = CodeReviewResponse {
        status: "success".to_string(),
        total_issues: issues.len(),
        issues
    };

    Json(response)
}
