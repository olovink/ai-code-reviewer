# ai-code-reviewer

A small HTTP service that reviews Rust source code and reports potential issues.

## Checks

- empty submission;
- syntax errors (with the line where parsing failed);
- functions with an empty body;
- `unwrap()` calls that may panic.

## Running

```sh
cargo run
```

The server listens on `http://127.0.0.1:8080`.

## API

### `GET /`

Health check. Returns `Ai Code Reviewer API is running`.

### `POST /review`

Request body:

```json
{
  "code": "fn main() {\n    let value = Some(1).unwrap();\n}"
}
```

Response:

```json
{
  "status": "success",
  "total_issues": 1,
  "issues": [
    {
      "line": 2,
      "serenity": "error",
      "message": "Potential panic: unwrap() was used",
      "suggestion": "Consider using expect(), match, or the ? operator"
    }
  ]
}
```

## Tests

```sh
cargo test
```
