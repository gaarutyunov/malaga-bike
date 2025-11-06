# Contributing to Malaga Bike Lanes

Thank you for contributing to the Malaga Bike Lanes project!

## Developer Documentation

All developer documentation, guidelines, and best practices have been consolidated into **[CLAUDE.md](CLAUDE.md)**.

Please refer to CLAUDE.md for:
- Development setup and prerequisites
- Common commands (Rust, testing, git)
- Code quality requirements (cargo fmt, clippy)
- Testing requirements and standards
- Pull request process
- Repository conventions
- File structure and key functions
- CI/CD information

## Quick Start

```bash
# Setup
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli
npm install
git config core.hooksPath .githooks

# Before every commit
cargo fmt
cargo clippy -- -D warnings
npm test

# Development
dx serve
```

## Code of Conduct

Be respectful, inclusive, and professional in all interactions.

---

For complete documentation, see **[CLAUDE.md](CLAUDE.md)**.
