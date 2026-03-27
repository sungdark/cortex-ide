# AGENTS.md — Cortex Desktop

## Project Purpose

Cortex Desktop is an AI-powered development environment (IDE) built with Rust and Iced. It provides a native GUI for AI coding agents with features including an integrated terminal, LSP support, debugger (DAP), Git integration, extension hosting, and multi-provider AI chat/agent orchestration.

## Architecture Overview

```
+------------------------------------------------------------------+
|  src-iced/ (Iced GUI Application)                                |
|  +                                                              +
|  | main.rs          Application entry point                     |
|  | app.rs           Iced Sandbox application                     |
|  | message.rs       Message enum for UI events                  |
|  | theme/           Design tokens and theming                   |
|  | layout/          Main panel, content area layout              |
|  | widgets/         75+ UI components                            |
|  |   - editor/      Code editor (gutter, minimap, cursor)        |
|  |   - terminal/    Terminal widget (grid, scroll, input)       |
|  |   - ai/          AI chat panel, messages, code blocks         |
|  |   - git/         Status panel, diff viewer, commit panel     |
|  |   - debug/       Breakpoints, variables, callstack, watch    |
|  |   - lsp/         Hover, diagnostics, completion, signature   |
|  |   - settings/    Theme selector, keybindings panel            |
|  |   - workspace/   Filetree, tab bar, quick open, split pane   |
|  |   - sidebar/     Activity bar container and items             |
|  |   - extensions/  Extension marketplace, cards                 |
|  |   - a11y/        Accessibility (keyboard nav, focus ring)    |
|  +                                                              +
+------------------------------------------------------------------+
|  Workspace Crates (13 total)                                     |
|  +                                                              +
|  | cortex-app         App composition and launch                 |
|  | cortex-backend     File operations, watching, search, git    |
|  | cortex-editor      Code editor widget (xi-rope, tree-sitter)  |
|  | cortex-terminal    Terminal widget with PTY support           |
|  | cortex-pty         PTY terminal support for shell processes   |
|  | cortex-git-ui      Git UI components                          |
|  | cortex-lsp-ui      LSP UI components                          |
|  | cortex-lsp-client  LSP client implementation                  |
|  | cortex-dap-ui      Debug Adapter UI components                |
|  | cortex-dap-client  Debug Adapter Protocol client              |
|  | cortex-extensions  Extension system and marketplace           |
|  | cortex-render-ui   Rendering utilities                        |
|  +                                                              +
+------------------------------------------------------------------+
```

**Data Flow:** Iced widgets send Messages via user interactions → App update() processes messages → Command spawns async work via Tokio → Results update widget state. All UI is declarative via Iced's Elm-style architecture.

## Tech Stack

| Layer | Technology |
|-------|-----------|
| GUI Framework | Iced 0.13 (wgpu backend, canvas, svg) |
| Rust Edition | 2024 (rust-version 1.85) |
| Async Runtime | Tokio 1 (rt-multi-thread, sync, time, io-util, net, fs, process, macros) |
| Serialization | serde + serde_json |
| Error Handling | anyhow + thiserror |
| Logging | tracing 0.1 |
| Editor Engine | xi-rope 0.3 (text data structure) |
| Syntax Highlighting | tree-sitter 0.24 (Rust, TypeScript, Python grammars) |
| PTY | portable-pty 0.8 |
| Git | git2 0.19 |
| File Watching | notify 6 |
| LSP Types | lsp-types 0.97 |
| Accessibility | accesskit 0.24 |

## Critical Rules

1. **Never use blocking I/O in async code.** Tokio powers all async operations. Use `tokio::fs`, `tokio::time`, and `tokio::task::spawn_blocking()` for CPU-heavy work. Never block an async context.

2. **All shared state must be thread-safe.** Use `Arc<Mutex<T>>`, `Arc<parking_lot::Mutex<T>>`, or `DashMap` for shared state across async boundaries. Iced's Sandbox is single-threaded per window, but commands run on Tokio's thread pool.

3. **Credentials must use secure storage.** Never store API keys, passwords, or tokens in plaintext. Use OS keychain integration or secure memory types where appropriate.

4. **Iced uses an Elm-style architecture.** All UI updates flow through Messages. Do not mutate state directly. The `update()` function receives a Message and returns a Command. State changes happen via return values.

5. **Widgets are pure functions of state.** The `view()` function renders state to widgets. No side effects in view(). All user interactions produce Messages.

6. **Use workspace dependencies consistently.** Shared dependencies are defined in the root `Cargo.toml` under `[workspace.dependencies]`. Reference them with `workspace = true` in crate Cargo.toml files.

7. **Rust edition 2024 with strict linting.** The workspace enforces `edition = "2024"` and `rust-version = "1.85"`. Run `cargo clippy --all-targets -- -D warnings` before commits.

8. **Conventional commits required.** All commit messages follow Conventional Commits: `type(scope): description`. Types: `feat`, `fix`, `chore`, `docs`, `refactor`, `test`, `perf`, `ci`.

9. **Module organization.** Each widget domain lives in its own module under `widgets/`. Public APIs use `mod.rs` with re-exports. Keep modules focused and under 300 lines when possible.

10. **Accessibility is mandatory.** Use accesskit for screen reader support. All interactive elements need keyboard navigation and focus management. High contrast and reduced motion modes must be supported.

## Do / Don't

### DO
- Use `tokio::spawn` for async work from Iced Commands
- Use `Arc<Mutex<T>>` or `Arc<parking_lot::Mutex<T>>` for shared state
- Run `cargo fmt --all` before committing
- Run `cargo clippy --all-targets -- -D warnings` before committing
- Use `tracing::{info, warn, error}` for logging (not `println!`)
- Keep widget modules focused on a single domain
- Use the theme system for all colors and spacing
- Return Commands from `update()` for side effects

### DON'T
- Don't use `unwrap()` or `expect()` in production paths without justification
- Don't store secrets in config files
- Don't block async contexts with synchronous I/O
- Don't mutate state in `view()` functions
- Don't skip accessibility features for new widgets
- Don't hardcode colors — use theme tokens
- Don't exceed 300 lines per module — split into submodules

## Build & Test Commands

### Development
```bash
cargo build --workspace           # Build all workspace crates
cargo build --workspace --release # Optimized build (LTO enabled)
cargo check --workspace           # Fast type check
cargo test --workspace            # Run all tests
cargo test --workspace -- --nocapture  # Run tests with output
```

### Code Quality
```bash
cargo fmt --all                   # Format all Rust code
cargo fmt --all -- --check        # Check formatting
cargo clippy --all-targets        # Run linter
cargo clippy --all-targets -- -D warnings  # Strict linting
```

### Application
```bash
cargo run --package cortex-iced    # Run the Iced GUI application
```

## Git Hooks

| Hook | What it does |
|------|-------------|
| `pre-commit` | Runs `cargo +nightly fmt --all -- --check` (Rust formatting) |
| `pre-push` | Full quality gate: Rust fmt + clippy + tests |

Both hooks respect `SKIP_GIT_HOOKS=1` environment variable to bypass checks when needed.

Hooks are configured via `git config core.hooksPath .githooks` and live in `.githooks/`.

## Project Structure

```
cortex-ide/
+-- Cargo.toml                  # Workspace definition (13 crates)
+-- AGENTS.md                   # This file
+-- README.md                   # Project overview
+-- .gitignore                  # Git ignore patterns
+-- .githooks/                  # Git hooks (pre-commit, pre-push)
+-- VERSION                     # Current version
+-- src-iced/                   # Iced GUI application shell
|   +-- Cargo.toml              # App dependencies (integrates all crates)
|   +-- assets/                 # Static assets (icons, fonts)
|   +-- src/
|       +-- main.rs             # Entry point
|       +-- app.rs              # Iced Sandbox application
|       +-- message.rs          # UI Message enum
|       +-- lib.rs              # Library exports
|       +-- theme/              # Design tokens, colors
|       +-- layout/             # Panel layouts
|       +-- widgets/           # 75+ UI components
|           +-- editor/         # Code editor (cursor, gutter, minimap, find/replace)
|           +-- terminal/       # Terminal (grid, scroll, input)
|           +-- ai/             # AI panel (chat, messages, code blocks)
|           +-- git/            # Git UI (status, diff, commit)
|           +-- debug/          # Debugger (breakpoints, variables, callstack)
|           +-- lsp/            # LSP features (hover, completion, diagnostics)
|           +-- settings/       # Settings panels
|           +-- workspace/      # File tree, tabs, quick open
|           +-- sidebar/        # Activity bar
|           +-- extensions/     # Extension marketplace
|           +-- a11y/           # Accessibility
|           +-- shared/         # Shared components (buttons, empty state)
|           +-- header/         # Top bar
|           +-- footer/         # Status bar
|           +-- welcome/        # Welcome screen
|           +-- toggle/         # Toggle switches
|       +-- icons/              # Icon definitions
|       +-- fonts/              # Font loading
+-- cortex-app/                 # App composition and launch logic
+-- cortex-backend/             # File ops, watching, search, git backend
+-- cortex-editor/              # Code editor widget (xi-rope, tree-sitter)
+-- cortex-terminal/            # Terminal widget
+-- cortex-pty/                 # PTY management (shell processes)
+-- cortex-git-ui/              # Git UI components
+-- cortex-lsp-ui/              # LSP UI components
+-- cortex-lsp-client/          # LSP client implementation
+-- cortex-dap-ui/              # DAP UI components
+-- cortex-dap-client/          # Debug Adapter Protocol client
+-- cortex-extensions/          # Extension system
+-- cortex-render-ui/           # Rendering utilities
```

## Workspace Crates

| Crate | Purpose |
|-------|---------|
| `cortex-app` | App composition, initialization, lifecycle management |
| `cortex-backend` | File system operations, watching, search, git backend services |
| `cortex-editor` | Code editor widget using xi-rope for text and tree-sitter for syntax |
| `cortex-terminal` | Terminal emulator widget |
| `cortex-pty` | PTY (pseudo-terminal) management for shell process support |
| `cortex-git-ui` | Git UI components (status panel, diff viewer, commit panel) |
| `cortex-lsp-ui` | LSP UI components (hover, diagnostics, completion widgets) |
| `cortex-lsp-client` | LSP client protocol implementation |
| `cortex-dap-ui` | Debugger UI components (breakpoints, variables, callstack) |
| `cortex-dap-client` | Debug Adapter Protocol client implementation |
| `cortex-extensions` | Extension system, plugin loading, marketplace |
| `cortex-render-ui` | Shared rendering utilities and primitives |
| `cortex-iced` (src-iced) | Main Iced application shell, integrates all crates |
