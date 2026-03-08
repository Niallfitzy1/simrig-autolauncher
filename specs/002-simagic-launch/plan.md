# Implementation Plan: Simagic Alpha Base Detection and SimPro Launch

**Branch**: `002-simagic-launch` | **Date**: 2026-03-08 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/002-simagic-launch/spec.md`

## Summary

Detect when the Simagic Alpha Base wheel base is plugged into USB and automatically
launch SimPro from its default installation path. A background thread watches for USB
hotplug events using `nusb`; on a qualifying device arrival it signals the main thread
via an `mpsc` channel, which checks that SimPro is not already running before launching
it. A notification is shown if SimPro cannot be found.

## Technical Context

**Language/Version**: Rust 2024 edition (stable toolchain)
**Primary Dependencies**: `nusb` v0.2, `windows-sys` v0.61 (extended features),
`notify-rust` v4 (already present)
**Storage**: N/A — no configuration persistence in this feature scope
**Testing**: `cargo test` (unit tests via `#[cfg(test)]` modules)
**Target Platform**: Windows 11 x86-64
**Project Type**: Desktop background application (system tray)
**Performance Goals**: Device arrival → SimPro launch within 5 s; idle memory <30 MB
**Constraints**: No duplicate SimPro instances; startup-connected devices must not
trigger a launch
**Scale/Scope**: Single-user, single-machine

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Gate | Status |
|-----------|------|--------|
| I. Simplicity & Readability | Each module one responsibility; nesting ≤3 levels | ✅ PASS — `usb.rs` watches only; `launcher.rs` launches only |
| II. No Duplication | Process-check and launch logic in one place | ✅ PASS — `launcher.rs` owns all process/launch logic |
| III. Test Coverage | Public functions have `#[cfg(test)]` unit tests | ✅ PASS — `is_running()` and path-exists check are independently testable |
| IV. Rustdoc Documentation | All public items have `///` docs | ✅ PASS — enforced; `cargo doc --no-deps` must be clean |
| V. Performance Awareness | Idle <30 MB; blocking I/O off main thread | ✅ PASS — USB watch runs on background thread; main loop unchanged |

**Post-design re-check**: All gates pass. No complexity violations.

## Project Structure

### Documentation (this feature)

```text
specs/002-simagic-launch/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── modules.md       # Phase 1 output — internal module contracts
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── main.rs          # Event loop: Win32 pump + MenuEvent + USB channel receiver
├── tray.rs          # (existing) Tray icon construction
├── notification.rs  # (existing) Desktop notification wrapper
├── usb.rs           # NEW: USB hotplug watcher — background thread + mpsc sender
└── launcher.rs      # NEW: SimPro running-check and process launch
```

**Structure Decision**: Two new modules slot in alongside existing ones with no changes
to `tray.rs` or `notification.rs`. `main.rs` gains a USB channel receiver in its loop.
Future devices (P1000, GT Neo, PSVR2, etc.) extend `usb.rs` with additional VID/PID
entries — no structural change required.

## Complexity Tracking

No constitution violations. Section omitted.

---

## ⚠ Action Required Before Implementation

Two values must be confirmed by the developer before coding begins:

1. **Simagic Alpha Base VID/PID** ✅ Confirmed
   VID `0x0483` / PID `0x0522` (STMicroelectronics MCU, HID device).
   Ready to use in `src/usb.rs`.

2. **SimPro executable path** ✅ Confirmed
   `C:\Program Files (x86)\simpro\bin\simpro.exe`
   Ready to use in `src/launcher.rs`.
