# Quickstart: Simagic Alpha Base Detection and SimPro Launch

**Branch**: `002-simagic-launch`
**Date**: 2026-03-08

## Prerequisites

- Simagic Alpha Base physically available and USB cable to hand
- SimPro installed on the machine
- VID/PID confirmed and filled in `src/usb.rs` constants
- SimPro path confirmed and filled in `src/launcher.rs` constants

## Build

```bash
cargo build
```

## Verify the Feature

### Happy path — auto-launch

1. Close SimPro if it is open.
2. Run `cargo run`.
3. Plug in the Simagic Alpha Base USB cable.
4. SimPro MUST open within 5 seconds. No manual action required.

### No-duplicate guard

1. Leave SimPro running from the previous test.
2. Unplug and replug the USB cable.
3. A second SimPro window MUST NOT open.

### Startup suppression (FR-004)

1. Plug in the Simagic Alpha Base before launching the app.
2. Run `cargo run`.
3. SimPro MUST NOT launch automatically on startup.

### Missing SimPro path

1. Temporarily rename or move `SimPro.exe`.
2. Run `cargo run` and plug in the device.
3. A notification MUST appear within 5 seconds stating SimPro could not be found.
4. Restore `SimPro.exe` when done.

## Run Tests

```bash
cargo test
```

## Lint & Format

```bash
cargo fmt
cargo clippy -- -D warnings
cargo doc --no-deps
```
