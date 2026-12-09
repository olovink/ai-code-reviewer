use ai_code_reviewer::analyzer::analyze_code;

#[test]
fn detects_empty_code() {
    let issues = analyze_code("");

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].serenity, "error");
}

#[test]
fn accepts_non_empty_code() {
    let issues = analyze_code("fn main() { println!(\"hello\"); }");

    assert_eq!(issues.len(), 0);
}

#[test]
fn detects_empty_function_body() {
    let issues = analyze_code("fn do_nothing() {}");

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].line, 1);
    assert!(issues[0].message.contains("empty body"));
}

#[test]
fn detects_unwrap_and_reports_line() {
    let code = "fn main() {\n    let value = Some(1).unwrap();\n}";

    let issues = analyze_code(code);

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].line, 2);
    assert!(issues[0].message.contains("unwrap"));
}

#[test]
fn rejects_invalid_code() {
    let code = "fn main() {\n    let = 5;\n}";

    let issues = analyze_code(code);

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].serenity, "error");
    assert!(issues[0].message.contains("Failed to parse"));
}
