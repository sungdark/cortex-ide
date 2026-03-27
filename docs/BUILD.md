# Building Cortex IDE from Source

This guide covers building Cortex IDE on **Windows**, **macOS**, and **Linux**.

---

## Prerequisites

### All Platforms

| Tool | Version | Purpose |
|------|---------|---------|
| **Rust** | >= 1.85 (nightly) | Compilation |
| **Git** | >= 2.x | Source code management |

### Windows

| Tool | Purpose |
|------|---------|
| **Visual Studio Build Tools 2022** | C/C++ compiler (MSVC), required by native Rust crates |

Install Visual Studio Build Tools:
```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

### macOS

| Tool | Purpose |
|------|---------|
| **Xcode Command Line Tools** | C/C++ compiler, macOS SDK |

```bash
xcode-select --install
```

### Linux (Debian/Ubuntu)

```bash
sudo apt update
sudo apt install -y \
    build-essential \
    curl \
    pkg-config \
    libssl-dev
```

### Linux (Fedora/RHEL)

```bash
sudo dnf groupinstall "Development Tools"
sudo dnf install \
    openssl-devel \
    pkg-config
```

### Linux (Arch)

```bash
sudo pacman -S --needed \
    base-devel \
    openssl \
    pkg-config
```

---

## Install Rust

Cortex IDE requires the Rust nightly toolchain.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default nightly
```

On Windows, download and run [rustup-init.exe](https://rustup.rs/).

After installation, verify:

```bash
rustc --version   # Should be >= 1.85.0-nightly
cargo --version
```

---

## Clone & Build

### 1. Clone the repository

```bash
git clone https://github.com/CortexLM/cortex-ide.git
cd cortex-ide
```

### 2. Development build

```bash
cargo build --workspace
```

First build may take **5-15 minutes** as Rust compiles all dependencies. Subsequent builds are incremental and much faster.

### 3. Release build (optimized)

```bash
cargo build --workspace --release
```

Release builds enable LTO and other optimizations. Compilation takes longer, but the resulting binary is significantly faster.

---

## Available Commands

| Command | Description |
|---------|-------------|
| `cargo build --workspace` | Debug build of all workspace crates |
| `cargo build --workspace --release` | Optimized release build |
| `cargo test --workspace` | Run all tests |
| `cargo fmt --all` | Format all Rust code |
| `cargo clippy --all-targets` | Run linter checks |
| `cargo check --workspace` | Quick type check (no binary output) |

---

## Technology Stack

| Layer | Technology |
|-------|-----------|
| **Runtime** | Rust (edition 2024) |
| **GUI** | Iced (native, wgpu rendering) |
| **Editor** | Custom editor with syntax highlighting |
| **Terminal** | portable-pty + termwiz |
| **Git** | git2 (libgit2 bindings) |
| **LSP** | Custom client (LSP 3.17) |
| **DAP** | Custom client (Debug Adapter Protocol) |
| **AI** | Cortex Foundation inference network |
| **Build** | Cargo workspace |

---

## Project Structure

```
cortex-ide/
├── src/                      # Core library (AI, editor, LSP, DAP, etc.)
├── src-cli/                  # CLI entry point
├── src-app/                  # Iced GUI application
├── cortex_engine/            # Engine module (Config, Session, SSRF)
├── cortex_protocol/          # Protocol types (Event, Submission)
├── cortex_storage/           # Session persistence
├── docs/                     # Documentation
├── Cargo.toml                # Workspace manifest
└── rustfmt.toml              # Formatting configuration
```

---

## Troubleshooting

### Rust compilation fails with linker errors (Linux)

Make sure all system dependencies are installed:

```bash
sudo apt install build-essential pkg-config libssl-dev
```

### `cargo build` is very slow

First builds compile ~400 crates. This is normal. Enable sccache for faster rebuilds:

```bash
cargo install sccache
export RUSTC_WRAPPER=sccache
```

### Nightly Rust required

Cortex IDE uses Rust 2024 edition features. Ensure you're on nightly:

```bash
rustup default nightly
rustup update
```

---

## Running Tests

```bash
cargo test --workspace
```

Run specific tests:

```bash
cargo test --workspace -- <test_name>
```

---

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes
4. Run tests: `cargo test --workspace`
5. Run formatting: `cargo fmt --all -- --check`
6. Run linter: `cargo clippy --all-targets -- -D warnings`
7. Commit and push
8. Open a Pull Request
