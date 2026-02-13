# Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Development Setup

1. Clone and build:

   ```bash
   git clone https://github.com/CJHwong/rs-git-msg.git
   cd rs-git-msg
   cargo build
   ```

2. This project uses [`cargo-husky`](https://github.com/nickel-org/cargo-husky) for Git hooks. Running any Cargo command after cloning will set them up automatically. The pre-commit hook runs:

   - `cargo fmt` — code formatting
   - `cargo test` — test suite
   - `cargo clippy` — linting
   - `cargo check` — compilation check

   If any step fails, the commit is prevented.

## Testing

### Running tests

```bash
cargo test                    # all tests
cargo test test_name          # specific test
cargo test module_name        # specific module
cargo test -- --nocapture     # with stdout output
```

### Test coverage

Using [cargo-tarpaulin](https://github.com/xd009642/tarpaulin):

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Mock provider

The project includes a `MockProvider` for testing without real API calls:

```rust
use crate::ai::mock::MockProvider;

#[test]
fn test_with_mock() {
    let mock_provider = MockProvider::new("feat(test): add new feature");

    // Use the mock provider...

    let calls = mock_provider.get_calls();
    assert_eq!(calls[0], "expected prompt");
}
```

### Writing tests

- **Unit tests** go in the same file as the code they test, inside a `mod tests` block
- **Mock external services** — always use mocks for API calls
- **Test edge cases** — include error conditions and boundary inputs
- **Test public API** — ensure all public functions and methods have coverage

## Prompt Quality Evaluation

The `evals/` directory contains an automated [promptfoo](https://www.promptfoo.dev/) evaluation suite that tests generated commit message quality using LLM-as-judge and deterministic assertions.

### What it tests

9 curated diff scenarios:

| # | Scenario | Key assertion |
|---|----------|---------------|
| 1 | Docs-only (add docstring) | Type must be `docs` |
| 2 | Bug fix (off-by-one) | Type must be `fix` |
| 3 | New feature (add function) | Must name the new function |
| 4 | Refactor (rename variable) | Must describe rename, not logic change |
| 5 | Multi-file (config + code) | Must mention the new functionality |
| 6 | Large refactor (extract function, n=3) | All 3 messages about the same change |
| 7 | Source + test combo | Type must be `feat`, not `test` |
| 8 | Noisy diff (whitespace + real fix) | Must surface the real change |
| 9 | Rust-specific (error enum, Option->Result) | Must name specific identifiers |

Every scenario is checked against shared format assertions (conventional commit pattern, no markdown, subject length <=72 chars, imperative mood, no preamble) plus scenario-specific semantic assertions judged by GPT-4o-mini.

### Running the evaluation

```bash
# Prerequisites:
#   - Ollama running locally with the target model pulled
#   - OPENAI_API_KEY set (used by the judge model)
#   - promptfoo installed: npm install -g promptfoo

cd evals && promptfoo eval
```

View results in the browser:

```bash
promptfoo view
```

### Files

- `evals/promptfooconfig.yaml` — test scenarios, providers, and assertions
- `evals/prompt.txt` — Nunjucks template mirroring `build_prompt()` in `src/commit.rs`

## Submitting Changes

1. Add tests for any new features
2. Ensure all tests pass: `cargo test`
3. Format code: `cargo fmt`
4. Lint: `cargo clippy`
