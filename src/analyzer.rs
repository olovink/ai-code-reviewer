use crate::schemas::CodeIssue;

pub fn analyze_code(code: &str) -> Vec<CodeIssue> {
    let mut issues = Vec::new();

    if code.trim().is_empty() {
        issues.push(
            CodeIssue {
                line: 1,
                serenity: "error".to_string(),
                message: "The submitted code is empty".to_string(),
                suggestion: "Provide source code for review".to_string()
            }
        )
    }

    issues
}