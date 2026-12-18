# AXIS Browser

> A modern, open-source web browser built with Rust, Servo, and egui.

[![License: MPL 2.0](https://img.shields.io/badge/License-MPL_2.0-brightgreen.svg)](https://opensource.org/licenses/MPL-2.0)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![Servo](https://img.shields.io/badge/servo-webview-blue.svg)](https://servo.org)

## Overview

AXIS Browser is a privacy-focused, standards-compliant web browser built from the ground up using:

- **Rust** - Memory safety, concurrency, performance
- **Servo WebView** - Parallel, secure rendering engine
- **egui** - Immediate-mode GUI, native Rust
- **winit** - Cross-platform windowing
- **tokio** - Async runtime

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      axis-app (binary)                      │
├─────────────────────────────────────────────────────────────┤
│                        axis-ui                              │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
│  │  Chrome  │  │  Window  │  │  Theme   │  │  App     │   │
│  │ (Tabs,   │  │ Manager  │  │ (Light/  │  │ (Event   │   │
│  │  Address │  │ (winit)  │  │  Dark)   │  │  Loop)   │   │
│  │  Bar)    │  │          │  │          │  │          │   │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                      axis-core                              │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
│  │ Browser  │  │   Tab    │  │Navigation│  │ Config   │   │
│  │ Instance │  │ Manager  │  │Controller│  │ (figment)│   │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                      axis-servo                             │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
│  │ WebView  │  │ Embedder │  │   IPC    │  │  Error   │   │
│  │ Wrapper  │  │ (Traits) │  │ Channel  │  │ Handling │   │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │
├─────────────────────────────────────────────────────────────┤
│                    axis-platform                            │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
│  │ Window   │  │Clipboard │  │ FileDlg  │  │Notify    │   │
│  │ (Traits) │  │ Provider │  │ Provider │  │ Provider │   │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │
└─────────────────────────────────────────────────────────────┘
```

## Features (Planned)

### Phase 1 - MVP (Current)
- [x] Cargo workspace structure
- [ ] Native window (winit + egui)
- [ ] Servo WebView integration
- [ ] URL loading and basic rendering
- [ ] Tab management
- [ ] Navigation (back, forward, reload)
- [ ] Address bar with search

### Phase 2 - Browser Chrome
- [ ] Multiple tabs with drag-reorder
- [ ] History and bookmarks
- [ ] Downloads manager
- [ ] Settings UI
- [ ] Keyboard shortcuts
- [ ] Session restore

### Phase 3 - Web Platform
- [ ] JavaScript (ES2024+)
- [ ] WebAssembly
- [ ] WebGL / WebGPU
- [ ] WebRTC
- [ ] Service Workers / PWA

### Phase 4 - Developer Tools
- [ ] DevTools Protocol (CDP)
- [ ] Inspector, Console, Network
- [ ] Debugger with sourcemaps
- [ ] Performance profiler

### Phase 5 - Privacy & Security
- [ ] Tracker blocking (EasyList)
- [ ] Fingerprinting protection
- [ ] Cookie management
- [ ] HTTPS-only mode
- [ ] DNS over HTTPS

### Phase 6 - Extensions
- [ ] Manifest V3 API
- [ ] Extension store
- [ ] Themes
- [ ] User scripts

## Building

### Prerequisites

- Rust 1.75+ (via [rustup](https://rustup.rs))
- System dependencies for Servo/winit:
  - **Linux**: `libgtk-4-dev libwebkit2gtk-4.1-dev libssl-dev pkg-config`
  - **macOS**: Xcode Command Line Tools
  - **Windows**: Visual Studio Build Tools

### Build

```bash
# Clone repository
git clone https://github.com/axis-browser/axis-browser
cd axis-browser

# Build (debug)
cargo build

# Build (release)
cargo build --release

# Run
cargo run --bin axis-browser
```

### Development

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run tests
cargo test --workspace

# Check formatting
cargo fmt --check

# Run clippy
cargo clippy --workspace -D warnings

# Generate docs
cargo doc --workspace --no-deps --open
```

## Project Structure

```
axis-browser/
├── Cargo.toml                 # Workspace root
├── ARCHITECTURE.md            # Architecture documentation
├── ROADMAP.md                 # Development roadmap
├── README.md                  # This file
├── settings.default.toml      # Default configuration
├── crates/
│   ├── axis-app/              # Main binary
│   ├── axis-core/             # Core browser logic
│   ├── axis-servo/            # Servo WebView integration
│   ├── axis-ui/               # UI (egui + winit)
│   └── axis-platform/         # Platform abstraction
└── .github/
    └── workflows/             # CI/CD pipelines
```

## Configuration

Configuration is loaded from multiple sources (priority order):

1. CLI arguments
2. Environment variables (`AXIS_*`)
3. `settings.local.toml` (user overrides)
4. `settings.toml` (user config)
5. `settings.default.toml` (defaults)

Example `settings.toml`:

```toml
[general]
homepage = "https://duckduckgo.com"
restore_session = true
default_zoom = 1.0
enable_javascript = true

[privacy]
block_third_party_cookies = true
block_trackers = true
fingerprinting_protection = true
https_only = false

[appearance]
theme = "system"
show_bookmarks_bar = false
compact_mode = false

[network]
timeout_seconds = 30
proxy = { type = "system" }

[developer]
enable_devtools = true
remote_debugging_port = 9222
```

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Code Style

- Follow Rust standard style (`cargo fmt`)
- Pass clippy (`cargo clippy -D warnings`)
- Write tests for new functionality
- Update documentation for API changes

## License

Licensed under the Mozilla Public License 2.0 (MPL-2.0).

See [LICENSE](LICENSE) for details.

## Acknowledgments

- [Servo](https://servo.org) - The parallel browser engine
- [egui](https://github.com/emilk/egui) - Immediate mode GUI
- [winit](https://github.com/rust-windowing/winit) - Window handling
- [tokio](https://tokio.rs) - Async runtime
- [figment](https://github.com/serenity-rs/figment) - Configuration

## Roadmap

See [ROADMAP.md](ROADMAP.md) for detailed development phases.

## Community

- GitHub Issues: Bug reports and feature requests
- GitHub Discussions: Questions and ideas
- Discord: Real-time chat (coming soon)