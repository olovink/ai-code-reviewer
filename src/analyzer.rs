use crate::schemas::CodeIssue;
use proc_macro2::Span;
use syn::visit::Visit;
use syn::{ExprMethodCall, ItemFn, visit};

struct CodeVisitor {
    issues: Vec<CodeIssue>,
}

impl CodeVisitor {
    fn new() -> Self {
        Self::with_capacity(0)
    }

    fn with_capacity(capacity: usize) -> Self {
        Self {
            issues: Vec::with_capacity(capacity),
        }
    }

    fn add_issue(&mut self, span: Span, severity: &str, message: &str, suggestion: &str) {
        self.issues.push(CodeIssue {
            line: span.start().line,
            serenity: severity.to_string(),
            message: message.to_string(),
            suggestion: suggestion.to_string(),
        });
    }
}

impl<'ast> Visit<'ast> for CodeVisitor {
    fn visit_item_fn(&mut self, i: &'ast ItemFn) {
        if i.block.stmts.is_empty() {
            self.add_issue(
                i.sig.ident.span(),
                "error",
                "Function has an empty body.",
                "Consider implementing this function or removing it.",
            );
        }

        visit::visit_item_fn(self, i);
    }

    fn visit_expr_method_call(&mut self, i: &'ast ExprMethodCall) {
        if i.method == "unwrap" {
            self.add_issue(
                i.method.span(),
                "error",
                "Potential panic: unwrap() was used",
                "Consider using expect(), match, or the ? operator",
            );
        }

        visit::visit_expr_method_call(self, i);
    }
}

pub fn analyze_code(code: &str) -> Vec<CodeIssue> {
    let mut issues = Vec::new();

    if code.trim().is_empty() {
        issues.push(CodeIssue {
            line: 1,
            serenity: "error".to_string(),
            message: "The submitted code is empty".to_string(),
            suggestion: "Provide source code for review".to_string(),
        });

        return issues;
    }

    match syn::parse_file(code) {
        Ok(file) => {
            let mut visitor = CodeVisitor::new();
            visitor.visit_file(&file);
            issues.extend(visitor.issues);
        }
        Err(error) => issues.push(CodeIssue {
            line: error.span().start().line,
            serenity: "error".to_string(),
            message: format!("Failed to parse the submitted code: {error}"),
            suggestion: "Make sure the code is valid Rust syntax".to_string(),
        }),
    }

    issues.sort_by_key(|issue| issue.line);

    issues
}
