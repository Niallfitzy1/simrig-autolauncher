# Quickstart: System Tray Hello World

**Branch**: `001-tray-hello-world`
**Date**: 2026-03-08

## Prerequisites

- Rust stable toolchain (2024 edition) installed via `rustup`
- Windows 11 x86-64 machine
- An application icon file at `assets/icon.ico` (16×16 or 32×32 pixels)

## Build

```bash
cargo build
```

For an optimised release build:

```bash
cargo build --release
```

## Run

```bash
cargo run
```

The application will start silently — no window opens. Look for a new icon in the
Windows system tray (bottom-right corner of the taskbar).

## Verify the Feature

1. **Print Hello**: Right-click the tray icon → click "Print Hello".
   A toast notification titled "Hello" should appear in the bottom-right corner of
   the screen within 1 second.

2. **Exit**: Right-click the tray icon → click "Exit".
   The tray icon should disappear and the process should terminate within 1 second.

## Run Tests

```bash
cargo test
```

All unit tests must pass with zero failures.

## Check Documentation

```bash
cargo doc --no-deps --open
```

Zero warnings required before a feature is considered complete (constitution principle IV).

## Lint & Format

```bash
cargo fmt
cargo clippy -- -D warnings
```

Both must pass cleanly before committing.
