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

### `POST /review/ai`

The same request body, but the code is reviewed by an LLM. The service talks to any
OpenAI-compatible Chat Completions API (OpenAI, OpenRouter, Ollama, LM Studio, vLLM, ...).

Configuration via environment variables:

| Variable           | Default                     | Description                                        |
| ------------------ | --------------------------- | -------------------------------------------------- |
| `AI_API_KEY`       | _(none)_                    | API key; omit for local servers                    |
| `OPENCODE_API_KEY` | _(none)_                    | OpenCode Zen key; used if `AI_API_KEY` is not set   |
| `AI_BASE_URL`      | `https://api.openai.com/v1`  | Base URL of the OpenAI-compatible API               |
| `AI_MODEL`         | `gpt-4o-mini`               | Model name                                         |

If only `OPENCODE_API_KEY` is set, the service automatically uses
[OpenCode Zen](https://opencode.ai/docs/zen) (`https://opencode.ai/zen/v1`, model `big-pickle`).
`AI_BASE_URL` and `AI_MODEL` always override the preset.

Example against OpenCode Zen:

```sh
OPENCODE_API_KEY=... cargo run
```

Example against a local Ollama:

```sh
AI_BASE_URL=http://localhost:11434/v1 AI_MODEL=llama3.1 cargo run
```

Response has the same shape as `/review`. If the AI provider fails, the endpoint
returns `502` with `{"status": "error", "message": "..."}`.

## Tests

```sh
cargo test
```
