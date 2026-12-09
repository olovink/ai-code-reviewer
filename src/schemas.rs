use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CodeReviewRequest {
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct CodeIssue {
    pub line: usize,
    pub serenity: String,
    pub message: String,
    pub suggestion: String,
}

#[derive(Debug, Serialize)]
pub struct CodeReviewResponse {
    pub status: String,
    pub issues: Vec<CodeIssue>,
    pub total_issues: usize,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: String,
    pub message: String,
}
