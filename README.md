# Tic-Tac-Toe

A desktop Tic-Tac-Toe game built in Rust with [`eframe`](https://crates.io/crates/eframe) (`egui`). You play as **X** against the computer (**O**).

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (Edition 2021 or newer, including `cargo`)

## Run (Development)

```bash
cargo run
```

## Build & Run (Release)

Build an optimized release binary:

```bash
cargo build --release
```

The compiled executable will be generated at:
- **Windows:** `target/release/tictactoe.exe`
- **Linux / macOS:** `target/release/tictactoe`

Or build and run the release version directly:

```bash
cargo run --release
```

> **Note:** On Windows, release builds use `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so the extra console window is hidden when launching the app.
