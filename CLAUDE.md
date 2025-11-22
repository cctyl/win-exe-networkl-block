# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build and Development Commands

```bash
# Development build with debug output
cargo run

# Production build (optimizes for release, hides console)
cargo build --release

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Run clippy linter
cargo clippy
```

## Architecture Overview

This is a Windows-only GUI application built with Rust and eframe that manages Windows Firewall rules. The application follows a modular architecture:

### Core Modules

1. **main.rs** - Contains the main GUI application (`MyApp`) using eframe/egui, handles:
   - Chinese font loading (Microsoft YaHei fallback to SimHei)
   - Multi-threaded operations for non-blocking UI
   - State management for blocked apps and status messages
   - User interactions and event handling

2. **firewall.rs** - Windows firewall rule operations:
   - Uses PowerShell commands to create/delete firewall rules
   - Manages both inbound and outbound rules for each executable
   - Rules are prefixed with "RustWall:" for identification
   - Returns structured `BlockedApp` objects with rule names and paths

3. **storage.rs** - Local data persistence:
   - Stores firewall rules in `firewall_rules.json` in executable directory
   - Uses serde for JSON serialization
   - Provides CRUD operations for rule management

4. **utils.rs** - Utility functions:
   - Directory scanning for .exe files using walkdir
   - Recursive file discovery with extension filtering

### Key Design Patterns

- **Thread Safety**: Uses `Arc<Mutex<>>` for shared state between GUI and worker threads
- **Rule Naming**: Convention - outbound: `RustWall: [path]`, inbound: `RustWall: [path] (Inbound)`
- **Data Flow**: Local storage ↔ Firewall rules (bi-directional sync)
- **Error Handling**: Uses `anyhow` for error propagation throughout modules

### GUI Structure

The main application window provides:
- Directory selection for batch blocking
- List view of blocked apps with checkboxes for selection
- Batch operations (unblock selected, select all/clear all)
- Sync operations with actual firewall state
- Real-time status updates during operations

### Windows-Specific Details

- Requires Windows OS with PowerShell
- Uses Windows Firewall API via PowerShell commands
- Console hidden in release builds (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`)
- Includes `build.rs` for Windows resource compilation
- Administrator privileges may be required for firewall rule modification

### Important Constants

- PowerShell command flag: `CREATE_NO_WINDOW = 0x08000000`
- Rule prefix: `"RustWall:"`
- Storage file: `"firewall_rules.json"`
- Font paths: `"C:\\Windows\\Fonts\\msyh.ttc"` and fallback `"C:\\Windows\\Fonts\\simhei.ttf"`