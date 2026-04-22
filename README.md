# Gai - AI-Powered Commit Message Generator

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![CI](https://github.com/ChaserZ98/gai-rs/actions/workflows/ci.yml/badge.svg)

Gai is a ~~rapper~~ CLI tool that generates AI-powered commit messages by analyzing your changes. Built with Rust, it supports various AI providers and can generate messages in multiple languages.

## Features

- **AI Inference of Your Choice**: Support various AI providers, including Ollama, to generate commit messages.
- **Conventional Commits**: Generates messages following conventional commit format (feat, fix, docs, etc.)
- **Context-Aware**: Analyzes staged changes with file type awareness (config files, test files get special treatment)
- **Multi-language Prompts**: Supports English, Simplified Chinese, and Traditional Chinese
- **Interactive & Non-interactive**: Can auto-commit or prompt for confirmation based on your environment
- **Configurable**: YAML-based configuration for easy customization

## Installation

### Prerequisites

- Rust 1.78+ (edition 2024)
- Repo created by any supported VCS (see [below](#supported-vcs))
- Access to any supported model provider (see [below](#supported-model-providers))

### Using `scoop`

```bash
scoop install gai-rs
```

### Using `brew`
```bash
brew install gai-rs
```

### Build from Source

#### From crates.io

```bash
cargo install --locked gai-rs
```

#### From local source

```bash
git clone <repository-url>
cd gai-rs
cargo install --locked --path .
```

## Usage

```bash
# Basic usage - generates commit message for staged changes
gai generate

# Stage all changes and commit
gai generate --add-unstaged

# Preview without committing
gai generate --dry-run

# Skip confirmation prompt (non-interactive)
gai generate --no-confirm

# Use verbose logging for debugging
gai generate --verbose

# List available models
gai list-models
```

### Global Options

| Flag | Description |
|------|-------------|
| `--config <FILE>` | Path to custom config file |
| `--provider <PROVIDER>` | AI provider (default: ollama) |
| `--addr <URL>` | Model provider base URL (default: http://localhost:11434) |
| `--model <MODEL>` | Model name (default: gemma3:4b) |
| `-v`, `--verbose` | Enable verbose logging |

### Commands

- `generate`: Generate a commit message for staged changes
- `list-models`: List available AI models from your Ollama instance

## Configuration

Configuration is loaded from multiple locations in order (later overrides earlier):

1. **System defaults** (auto-detected language)
2. **User config**: `~/.config/gai/config.yaml`
3. **Project config**: `.gai/config.yaml` in git repository root
4. **Custom config**: Specified via `--config` flag
5. **Environment variables**: `GAI_<VAR_NAME>` (e.g., `GAI_MODEL`)
6. **Command-line arguments** (e.g., `--model`)

### Default Configuration

```yaml
log_level: info
max_files: 10
max_diff_lines: 50
model_provider:
  type: ollama
  model: gemma3:4b
  addr: http://localhost:11434
  timeout: 60
template:
  type: default
  language: en  # en, zh-CN, zh-Hant
add_unstaged: false
no_confirm: false
dry_run: false
```

## Project Structure

```
gai-rs/
|-- assets/                     # Static assets
├── container/                  # Dockerfile and other 
|                                 container-related files
├── prompt/                     # Prompt templates
└── src/
    ├── main.rs                 # Application entry point
    ├── lib.rs                  # Library root
    ├── domain/                 # Business logic
    │   ├── vcs.rs              # VCS trait and errors
    │   ├── model_provider.rs   # Model provider trait
    |   └── language.rs         # Language enum and parsing
    ├── infra/                  # Infrastructure implementations
    │   ├── vcs/
    │   │   └── local_git.rs    # Git VCS implementation
    │   └── model_provider/
    │       └── ollama.rs       # Ollama API client
    ├── port/                   # External interface adapters
    │   └── cli/                # CLI command handling
    │       ├── config/         # Configuration related
    │       ├── utils/          # Cli utility functions
    │       ├── app.rs          # Main application logic
    │       ├── args.rs         # CLI argument parsing
    |       └── prompt.rs       # Prompt builder
    └── utils.rs                # Utility functions
```

## Supported VCS

- [x] **Git** (full support for staged changes)
- [ ] ... (PR welcome)

## Supported Model Providers

- [x] **Ollama**
- [ ] ~~**OpenAI**/**OpenAI-compatible**~~ (PR welcome)
- [ ] ~~**Anthropic**~~ (PR welcome)
- [ ] ... (PR welcome)

## Supported Languages for Default Prompt
- [x] English (`en`)
- [x] Simplified Chinese (`zh-CN`)
- [x] Traditional Chinese (`zh-Hant`)
- [ ] ... (PR welcome)

## License

MIT - see [LICENSE](LICENSE) for details.

## Contributing

Contributions are welcome! Please feel free to report any issues or submit PRs.
