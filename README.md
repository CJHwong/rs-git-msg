# rs-git-msg

An AI-powered git commit message generator written in Rust.

## Features

- **AI-powered Commit Message Generation**: Generate high-quality commit messages using AI providers like OpenAI, Gemini, and Ollama. Easily switch between providers or use mock AI for testing.
- **Git Integration**: Seamlessly integrates with git workflows, supporting commit message generation, hooks, and more.
- **Easy Installation & Uninstallation**: Simple scripts (`install.sh`, `uninstall.sh`) for quick setup and removal.
- **Lazygit Demo**: Visual demonstration of usage with LazyGit (`lazygit.gif`).
- **Provider Factory Architecture**: Easily extend or swap AI providers using a modular provider factory system.
- **Mock & Test Support**: Includes mock implementations for testing and development without real API calls.
- **Coverage Reporting**: Integrated with tarpaulin for code coverage reports (`tarpaulin-report.html`).
- **Cross-platform Support**: Designed to work on macOS and other Unix-like systems.

## Installation

### Using pre-built binaries (quickest)

You can download and install pre-built binaries directly from GitHub Releases:

```bash
# Linux (amd64)
curl -L https://github.com/CJHwong/rs-git-msg/releases/latest/download/rs-git-msg-linux-amd64 -o /usr/local/bin/rs-git-msg && chmod +x /usr/local/bin/rs-git-msg

# macOS (amd64)
curl -L https://github.com/CJHwong/rs-git-msg/releases/latest/download/rs-git-msg-macos-amd64 -o /usr/local/bin/rs-git-msg && chmod +x /usr/local/bin/rs-git-msg
```

### Using the install script (recommended)

The easiest way to install rs-git-msg is using the provided install script:

```bash
# Clone the repository
git clone https://github.com/CJHwong/rs-git-msg.git
cd rs-git-msg

# Run the install script
./scripts/install.sh
```

The script will:

- Build the binary with optimizations
- Install it to an appropriate location in your PATH
- Set up necessary environment configurations if needed

### From source (manual)

1. Clone the repository
2. Build with Cargo:

    ```bash
    cargo build --release
    ```

3. Move the built executable to a location in your PATH:

    ```bash
    cp target/release/rs-git-msg ~/.local/bin/
    # or
    sudo cp target/release/rs-git-msg /usr/local/bin/
    ```

## Uninstallation

### Using the uninstall script

To remove rs-git-msg from your system, you can use the uninstall script:

```bash
./scripts/uninstall.sh
```

This script will:

- Remove the rs-git-msg binary from standard installation locations
- Clean up any configuration files created during use

### Manual uninstallation

To manually uninstall, simply remove the binary from where you installed it:

```bash
# If installed to ~/.local/bin
rm ~/.local/bin/rs-git-msg

# Or if installed to /usr/local/bin
sudo rm /usr/local/bin/rs-git-msg

# Optionally remove config files
rm -rf ~/.config/rs-git-msg
```

## Usage

Basic usage:

```bash
# Stage some changes first
git add .

# Generate a commit message
rs-git-msg
```

### Options

```txt
Usage: rs-git-msg [OPTIONS]

Options:
  -n, --number <NUMBERS>    Number of commit messages to generate (1-5) [default: 1]
  -i, --instructions <INSTRUCTIONS>
                            Additional context or instructions for the AI
  -v, --verbose             Enable verbose output
  -p, --provider <PROVIDER> AI provider to use [default: ollama] [possible values: ollama, openai, gemini]
  -m, --model <MODEL>       Model name to use (defaults to provider's default)
  -k, --api-key <API_KEY>   API key for the provider (not needed for Ollama)
  -u, --api-url <API_URL>   API base URL (defaults to provider's standard URL)
      --diff-alg <DIFF_ALG> Diff algorithm to use [default: default] [possible values: default, patience, minimal, difftastic]
  -h, --help                Print help
  -V, --version             Print version
```

### Examples

```bash
# Using Ollama with a different model
rs-git-msg -m llama3

# Generate 3 message options
rs-git-msg -n 3

# Using OpenAI's GPT-3.5 Turbo
rs-git-msg -p openai -m gpt-3.5-turbo -k your_api_key_here

# Using Gemini
rs-git-msg -p gemini -m gemini-2.0-flash -k your_api_key_here

# Enable verbose output for debugging
rs-git-msg -v
```

### Lazygit Integration

You can integrate rs-git-msg with [lazygit](https://github.com/jesseduffield/lazygit) for an even smoother workflow:

![Lazygit Integration Demo](lazygit.gif)

1. Run the setup script:

   ```bash
   ./scripts/setup-lazygit.sh
   ```

2. In lazygit, you can now use the `ctrl + g` (or `cmd + g` on macOS) key in the files view to generate a commit message automatically.

The command will:

- Generate a commit message using rs-git-msg
- Automatically populate the commit message field
- Use your configured AI provider and settings

#### Manual lazygit Setup

If you prefer to manually configure lazygit without running the setup script:

1. Locate your lazygit config file:
   - macOS: `~/Library/Application Support/lazygit/config.yml`
   - Linux/Others: `~/.config/lazygit/config.yml`

2. Add the following configuration to your `config.yml`:

   ```yaml
   customCommands:
     - key: <c-g>
       prompts:
         - type: input
           title: Additional Instructions (optional)
           key: Instructions
           initialValue: ""
         - type: menuFromCommand
           title: AI Commit Messages
           key: Msg
           command: 'rs-git-msg -n 5 {{if .Form.Instructions}}-i "{{.Form.Instructions}}"{{end}}'
       command: git commit -m "{{.Form.Msg}}"
       context: 'files'
       description: 'Generate commit message using rs-git-msg'
       loadingText: 'Generating commit messages...'
       stream: false
   ```

3. Save the file and lazygit should now have the new keybinding.

## Environment Variables

- `GEMINI_API_KEY`: Set your API key for Gemini (also used for OpenAI if no key is passed via `-k`)
- `RS_GIT_MSG_API_KEY`: **Deprecated.** Use `GEMINI_API_KEY` instead. Still works but emits a warning.

## AI Provider Setup

### Ollama (Default)

1. [Install Ollama](https://ollama.ai/download)
2. Pull the desired model: `ollama pull qwen2.5-coder` (or another model of your choice)
3. Run rs-git-msg (no API key needed)

### OpenAI

1. Create an account at [OpenAI](https://platform.openai.com/)
2. Generate an API key
3. Run rs-git-msg with `-p openai -k your_api_key`

### Gemini

To use the Gemini provider, you need to:

1. Obtain an API key from [Google AI Studio](https://aistudio.google.com/).
2. Set the `GEMINI_API_KEY` environment variable with your Gemini API key.
3. Use the `--provider gemini` flag when running `rs-git-msg`.

Example:

```bash
export GEMINI_API_KEY="your-api-key-here"
rs-git-msg --provider gemini
```

You can also specify the model and API URL if needed:

```bash
rs-git-msg --provider gemini --model gemini-2.0-flash --api-url https://generativelanguage.googleapis.com
```

## Development Guide

### Git Hooks

This project uses `cargo-husky` to manage Git hooks. When you clone the repository and run any Cargo command, the Git hooks will be automatically set up.

The pre-commit hook will:

1. Format your code with `cargo fmt`
2. Run tests with `cargo test`
3. Run linting checks with `cargo clippy`
4. Verify the code compiles with `cargo check`

If any of these steps fail, the commit will be prevented.

### Testing Guide

This project has a comprehensive test suite. Here's how to run and work with the tests:

### Running Tests

To run all tests in the project:

```bash
cargo test
```

To run tests with output (including println statements):

```bash
cargo test -- --nocapture
```

To run a specific test:

```bash
cargo test test_name
```

To run tests in a specific module:

```bash
cargo test module_name
```

### Test Coverage

To check test coverage, you can use tools like [cargo-tarpaulin](https://github.com/xd009642/tarpaulin):

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html
```

### Mock Provider

For testing without a real AI provider, the project includes a `MockProvider` implementation:

```rust
use crate::ai::mock::MockProvider;

#[test]
fn test_with_mock() {
    // Create a mock provider with a predefined response
    let mock_provider = MockProvider::new("feat(test): add new feature");
    
    // Use the mock provider
    // ...
    
    // Check what prompts were sent to the mock
    let calls = mock_provider.get_calls();
    assert_eq!(calls[0], "expected prompt");
}
```

### Writing Tests

When adding new features, please follow these guidelines for tests:

1. **Unit Tests**: Place them in the same file as the code they test, within a `mod tests` block
2. **Mock External Services**: Always use mocks for external services like API calls
3. **Test Edge Cases**: Include tests for error conditions and edge cases
4. **Test Public API**: Ensure all public functions and methods have tests

### Prompt Quality Evaluation

The `evals/` directory contains an automated [promptfoo](https://www.promptfoo.dev/) evaluation suite that tests the quality of generated commit messages using LLM-as-judge and deterministic assertions.

#### What it tests

9 curated diff scenarios covering:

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
| 9 | Rust-specific (error enum, Option→Result) | Must name specific identifiers |

Every scenario is checked against shared format assertions (conventional commit pattern, no markdown, subject length ≤72 chars, imperative mood, no preamble) plus scenario-specific semantic assertions judged by GPT-4o-mini.

#### Running the evaluation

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

#### Files

- `evals/promptfooconfig.yaml` — test scenarios, providers, and assertions
- `evals/prompt.txt` — Nunjucks template mirroring `build_prompt()` in `src/commit.rs`

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

When contributing, please:

1. Add tests for any new features
2. Ensure all tests pass with `cargo test`
3. Run `cargo fmt` for consistent code formatting
4. Run `cargo clippy` to catch common issues
