# Implementation Plan: System Tray Hello World

**Branch**: `001-tray-hello-world` | **Date**: 2026-03-08 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/001-tray-hello-world/spec.md`

## Summary

Build a minimal Windows system tray application that displays a tray icon with a
two-item context menu ("Print Hello" and "Exit"). Selecting "Print Hello" shows a
desktop toast notification. Selecting "Exit" terminates the process cleanly. This is
the foundational shell of the SimRig Auto Launcher — future USB detection, app launching,
and configuration features will be added as modules alongside the ones established here.

## Technical Context

**Language/Version**: Rust 2024 edition (stable toolchain)
**Primary Dependencies**: `tray-icon` v0.21, `notify-rust` v4
**Storage**: N/A
**Testing**: `cargo test` (unit tests via `#[cfg(test)]` modules)
**Target Platform**: Windows 11 x86-64
**Project Type**: Desktop background application (system tray)
**Performance Goals**: Startup ≤2 s; menu response ≤1 s; idle memory <30 MB
**Constraints**: No visible window on launch; no duplicate tray icon on re-launch
**Scale/Scope**: Single-user, single-machine

> **⚠ Crate correction**: The spec referenced `notify` (a filesystem watcher). The
> correct crate for desktop notifications is `notify-rust`. See `research.md` Decision 2.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Gate | Status |
|-----------|------|--------|
| I. Simplicity & Readability | Each module has one responsibility; nesting ≤3 levels | ✅ PASS — tray, notification, and main are separate modules |
| II. No Duplication | No repeated logic across modules | ✅ PASS — notification sending is in one place (`notification.rs`) |
| III. Test Coverage | Every public function has a unit test | ✅ PASS — public functions in `tray.rs` and `notification.rs` will have `#[cfg(test)]` tests |
| IV. Rustdoc Documentation | All public items have `///` docs with standard headings | ✅ PASS — enforced per constitution; `cargo doc --no-deps` must be clean |
| V. Performance Awareness | Startup ≤2 s; idle <30 MB; no busy-wait | ✅ PASS — polling loop uses `std::thread::sleep(16ms)`; no busy-wait |

**Post-design re-check**: All gates pass. No complexity violations to justify.

## Project Structure

### Documentation (this feature)

```text
specs/001-tray-hello-world/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── tray-menu.md     # Phase 1 output — tray menu item contract
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── main.rs          # Entry point: initialises tray, runs Win32 message pump
├── tray.rs          # Builds and owns the TrayIcon; exposes menu item IDs
└── notification.rs  # Wraps notify-rust; exposes send_hello()

tests/               # Integration tests (none required for this feature yet)
```

**Structure Decision**: Single-project layout. `main.rs` wires the modules together and
owns the event loop. `tray.rs` and `notification.rs` are pure feature modules with no
cross-dependency on each other. This layout leaves clear insertion points for future
modules (`usb.rs`, `launcher.rs`, `config.rs`) without modifying existing files.

## Complexity Tracking

No constitution violations. Section omitted.