use ai_code_reviewer::analyzer::analyze_code;

#[test]
fn detects_empty_code() {
    let issues = analyze_code("");

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].serenity, "error");
}

#[test]
fn accepts_non_empty_code() {
    let issues = analyze_code("fn main() { } ");

    assert_eq!(issues.len(), 0);
}
