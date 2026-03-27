# Cortex IDE - Project Structure

> Pure Rust/Iced architecture for AI-native IDE development.

## Architecture Overview

```
┌──────────────────────────────────────────────────────────────────┐
│  GUI Application (src-iced)                                      │
│  Iced-based desktop application with wgpu rendering              │
│  ├── widgets/      15 widget directories (editor, terminal, AI)  │
│  ├── layout/      Content area, main panel                       │
│  ├── theme/        Design tokens, color schemes                   │
│  ├── icons/        Sidebar, footer, header icons                  │
│  └── fonts/        Custom font loading                            │
├──────────────────────────────────────────────────────────────────┤
│  Core UI Crates (cortex-*-ui)                                    │
│  ├── cortex-editor/     Text editor engine (buffer, rendering)   │
│  ├── cortex-terminal/   Terminal UI with PTY integration        │
│  ├── cortex-git-ui/     Git status, diff, commit panels         │
│  ├── cortex-lsp-ui/     LSP hover, completions, diagnostics      │
│  ├── cortex-dap-ui/     Debugger panels (breakpoints, variables) │
│  └── cortex-extensions/ Extension card, marketplace UI          │
├──────────────────────────────────────────────────────────────────┤
│  Client Crates (Protocol Implementation)                          │
│  ├── cortex-lsp-client/ LSP 3.17 protocol client                │
│  ├── cortex-dap-client/ DAP protocol client                      │
│  └── cortex-pty/        PTY management (reader/writer)           │
├──────────────────────────────────────────────────────────────────┤
│  Backend Services (cortex-backend)                                │
│  File operations, watching, search, Git ops, history tracking    │
├──────────────────────────────────────────────────────────────────┤
│  Application Composition (cortex-app)                             │
│  State management, workspace, settings, AI integration           │
├──────────────────────────────────────────────────────────────────┤
│  Rendering Layer (cortex-render-ui)                              │
│  VIBE IDE screen, animations, theme tokens, visual tests        │
└──────────────────────────────────────────────────────────────────┘
```

---

## Top-Level File Map

```
cortex-ide/
├── AGENTS.md                     # Agent instructions for development
├── README.md                     # Project overview & roadmap
├── PROJECT_STRUCTURE.md          # This file
├── VERSION                       # Current version
├── Cargo.toml                    # Workspace configuration (13 members)
├── Cargo.lock                    # Dependency lockfile
├── .gitignore                    # Git ignore patterns
├── .githooks/                    # Git hooks
│   ├── pre-commit                # cargo fmt check
│   └── pre-push                  # cargo clippy + test
├── .sisyphus/                    # Task orchestration metadata
├── assets/                       # Project assets (banner)
├── docs/                         # Documentation
│   └── BUILD.md                  # Build instructions
├── platform/                     # Platform-specific code
├── target/                       # Build artifacts
├── src-iced/                     # Iced GUI application
├── cortex-app/                   # App composition crate
├── cortex-backend/               # Backend services
├── cortex-dap-client/            # DAP client
├── cortex-dap-ui/                # Debugger UI
├── cortex-editor/                # Editor engine
├── cortex-extensions/            # Extension system
├── cortex-git-ui/                # Git UI components
├── cortex-lsp-client/            # LSP client
├── cortex-lsp-ui/                # LSP UI components
├── cortex-pty/                   # PTY management
├── cortex-render-ui/             # Rendering layer
└── cortex-terminal/              # Terminal UI
```

---

## Workspace Crates (13 members)

| Crate | Purpose | Key Files |
|-------|---------|-----------|
| `src-iced` | Iced GUI application shell | `app.rs`, `main.rs`, `message.rs`, `theme.rs` |
| `cortex-app` | App composition, state, settings | `workspace/`, `settings/`, `ai/`, `backend/` |
| `cortex-backend` | File ops, watching, search, Git | `files.rs`, `search.rs`, `git.rs`, `watch.rs` |
| `cortex-editor` | Text editor engine | `buffer.rs`, `editor_buffer.rs`, `render/`, `viewport.rs` |
| `cortex-terminal` | Terminal UI components | `pty.rs`, `layout.rs`, `search.rs`, `theme.rs` |
| `cortex-git-ui` | Git status, commit, diff UI | `settings.rs` |
| `cortex-lsp-ui` | LSP UI widgets | `hover.rs`, `completion.rs`, `diagnostics.rs`, `signature.rs` |
| `cortex-dap-ui` | Debugger UI panels | `breakpoint.rs`, `variables.rs`, `callstack.rs`, `watch.rs` |
| `cortex-extensions` | Extension UI | `marketplace.rs`, `extension.rs`, `permissions.rs` |
| `cortex-lsp-client` | LSP protocol client | `client.rs`, `transport.rs`, `capabilities.rs`, `types.rs` |
| `cortex-dap-client` | DAP protocol client | `client.rs`, `session.rs`, `protocol.rs` |
| `cortex-pty` | PTY management | `pty.rs`, `reader.rs`, `writer.rs` |
| `cortex-render-ui` | Rendering layer | `screens/vibe/`, `animations/`, `theme/`, visual tests |

---

## src-iced/ - Iced GUI Application

### Entry Points

| File | Purpose |
|------|---------|
| `src/main.rs` | Binary entry, launches application |
| `src/lib.rs` | Library exports |
| `src/app.rs` | Main application state and update loop |
| `src/message.rs` | Message enum for Iced architecture |
| `src/theme.rs` | Theme configuration and tokens |

### Widgets (`src-iced/src/widgets/`) - 15 Directories

| Directory | Description |
|-----------|-------------|
| `editor/` | Editor widget (cursor, gutter, minimap, panel, find_replace, renderer) |
| `terminal/` | Terminal widget (grid, input, scroll) |
| `ai/` | AI components (chat_panel, message, code_block) |
| `git/` | Git UI (commit_panel, diff_viewer, status_panel, panel) |
| `debug/` | Debug UI (breakpoints, callstack, variables, watch) |
| `lsp/` | LSP UI (completion, diagnostics, hover, signature) |
| `extensions/` | Extension UI (marketplace, extension_card) |
| `settings/` | Settings panels (keybindings, theme_selector, settings_panel) |
| `sidebar/` | Sidebar components (container, item) |
| `workspace/` | Workspace UI (filetree, quick_open, split_pane, tab_bar, context_menu) |
| `welcome/` | Welcome screen (quick_actions) |
| `shared/` | Shared components (button, empty_state) |
| `toggle/` | Toggle widgets (vibe_ide) |
| `a11y/` | Accessibility (focus_ring, keyboard_nav) |
| `header/` | Header bar |
| `footer/` | Footer/status bar |
| `panel/` | Generic panel component |

### Theme (`src-iced/src/theme/`)

| File | Description |
|------|-------------|
| `tokens.rs` | Design tokens (colors, spacing, typography) |

### Icons (`src-iced/src/icons/`)

| File | Description |
|------|-------------|
| `sidebar.rs` | Sidebar icons |
| `header.rs` | Header icons |
| `footer.rs` | Footer icons |

### Layout (`src-iced/src/layout/`)

| File | Description |
|------|-------------|
| `main_panel.rs` | Main panel layout |
| `content_area.rs` | Content area rendering |

---

## cortex-app/ - Application Composition

### Modules

| Directory | Files | Description |
|-----------|-------|-------------|
| `workspace/` | 6 files | Workspace management (workspace.rs, filetree, tabs, panes, quickopen, breadcrumbs) |
| `settings/` | 5 files | Settings (settings.rs, keybindings, theme, fonts, language) |
| `ai/` | 5 files | AI integration (chat.rs, code_block, prompts, streaming) |
| `backend/` | 4 files | Backend state (state.rs, events.rs, direct_calls) |
| `design/` | 2 files | Design system (tokens.rs) |
| `accessibility/` | 5 files | Accessibility (focus, keyboard_nav, widget_a11y, accesskit) |

---

## cortex-editor/ - Text Editor Engine

| File | Description |
|------|-------------|
| `buffer.rs` | Text buffer operations |
| `editor_buffer.rs` | Editor buffer with cursor, selection, undo |
| `viewport.rs` | Viewport management and scrolling |
| `gutter.rs` | Line number gutter rendering |
| `minimap.rs` | Minimap rendering |
| `folding.rs` | Code folding |
| `highlight.rs` | Syntax highlighting |
| `syntax.rs` | Tree-sitter integration |
| `search.rs` | Search and replace |
| `multi_cursor.rs` | Multiple cursor support |
| `history.rs` | Undo/redo history |
| `diff_indicator.rs` | Git diff indicators in gutter |
| `render/` | Rendering primitives (line.rs, mod.rs) |

---

## cortex-terminal/ - Terminal UI

| File | Description |
|------|-------------|
| `pty.rs` | PTY integration |
| `layout.rs` | Terminal layout |
| `search.rs` | Terminal search |
| `theme.rs` | Terminal theming |
| `shell_integration.rs` | Shell integration (OSC sequences) |

---

## cortex-backend/ - Backend Services

| File | Description |
|------|-------------|
| `files.rs` | File system operations |
| `search.rs` | Project-wide search |
| `git.rs` | Git operations via git2 |
| `watch.rs` | File system watching (notify) |
| `history.rs` | Local file history |
| `state.rs` | Backend state management |

---

## cortex-lsp-client/ - LSP Protocol

| File | Description |
|------|-------------|
| `client.rs` | LSP client implementation |
| `transport.rs` | JSON-RPC transport |
| `capabilities.rs` | Server capabilities |
| `types.rs` | LSP type definitions |

---

## cortex-dap-client/ - DAP Protocol

| File | Description |
|------|-------------|
| `client.rs` | DAP client implementation |
| `session.rs` | Debug session management |
| `protocol.rs` | DAP protocol types |

---

## cortex-pty/ - PTY Management

| File | Description |
|------|-------------|
| `pty.rs` | PTY creation and management |
| `reader.rs` | Async PTY reader |
| `writer.rs` | Async PTY writer |

---

## cortex-render-ui/ - Rendering Layer

| Directory | Files | Description |
|-----------|-------|-------------|
| `screens/vibe/` | 3 files | VIBE IDE screen (screen.rs, variant.rs) |
| `animations/` | 2 files | Animation system (transitions, mod) |
| `theme/` | 2 files | Theme tokens |
| `widgets/editor/` | 3 files | Editor widgets (tabs, panel, minimap, gutter) |
| `tests/visual/` | 2 files | Visual screenshot tests |

---

## Build Commands

### Rust Workspace

```bash
cargo build --workspace                      # Build all crates
cargo build --release --workspace             # Release build
cargo test --workspace                       # Run all tests
cargo fmt --all -- --check                   # Check formatting
cargo clippy --all-targets -- -D warnings    # Lint
cargo run -p cortex-iced                     # Run GUI application
```

### Individual Crates

```bash
cargo build -p cortex-editor      # Build editor crate
cargo build -p cortex-terminal     # Build terminal crate
cargo test -p cortex-backend      # Test backend services
cargo run -p cortex-iced          # Run the application
```

---

## Tech Stack

| Component | Technology | Version |
|-----------|-----------|---------|
| GUI Framework | Iced | 0.13 |
| Rendering | wgpu | (via Iced) |
| Async Runtime | Tokio | 1.x (full features) |
| Serialization | serde + serde_json | 1.x |
| Error Handling | anyhow + thiserror | 1.x |
| Logging | tracing | 0.1.x |
| File Watching | notify | 6.x |
| Git | git2 | 0.19 |
| Regex | regex | 1.x |
| Tree-sitter | tree-sitter | 0.24 |
| Text Buffer | xi-rope | 0.3 |
| Accessibility | accesskit | 0.24 |
| Accesskit winit | accesskit_winit | 0.32 |

---

## Dependencies (Cargo.toml workspace)

```toml
[workspace]
resolver = "2"
members = [
    "cortex-editor",
    "cortex-terminal",
    "cortex-git-ui",
    "cortex-lsp-ui",
    "cortex-dap-ui",
    "cortex-extensions",
    "cortex-backend",
    "cortex-lsp-client",
    "cortex-dap-client",
    "cortex-pty",
    "cortex-app",
    "cortex-render-ui",
    "src-iced",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
```

---

## Git Hooks

| Hook | What it does |
|------|-------------|
| `pre-commit` | `cargo +nightly fmt --all -- --check` |
| `pre-push` | Full quality gate: cargo fmt, clippy, test |

Hooks respect `SKIP_GIT_HOOKS=1` environment variable.

---

## Project Statistics

| Metric | Count |
|--------|-------|
| Workspace crates | 13 |
| Rust source files | ~175 |
| Widget directories | 15 (in src-iced/widgets/) |
| Lines of Rust code | ~15,000+ |
