# Research: QOL Improvements — Launchable Abstraction, Single Instance, Startup Launch & Lifecycle Cleanup

**Branch**: `005-qol-improvements` | **Date**: 2026-03-08

---

## Decision 1: Single-Instance Enforcement

**Decision**: Use a Windows named mutex (`CreateMutexW`) checked at startup via `GetLastError()`.

**Rationale**: The named mutex is the canonical Windows pattern for single-instance enforcement. It is:
- OS-managed (survives crashes — no stale lock files)
- Lightweight (one syscall on startup)
- Reliable: `CreateMutexW` with an existing name returns the existing handle AND sets `GetLastError()` to `ERROR_ALREADY_EXISTS` (183)

**Implementation**:
```rust
// Needs Win32_System_Threading feature in windows-sys
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};

// Encode a null-terminated wide string for the mutex name
let name: Vec<u16> = "Global\\SimRigAutoLauncherMutex\0"
    .encode_utf16()
    .collect();

let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
    // Another instance is running — exit cleanly
    std::process::exit(0);
}
// IMPORTANT: keep `handle` alive for the duration of the process.
// Bind it to a variable that is not dropped until main() returns.
```

**Alternatives considered**:
- Lock file: Stale files if app crashes; requires cleanup logic. Rejected.
- Named pipe server: Overkill; could support IPC to focus existing window, but not required here. Rejected.
- Socket: Cross-platform but unnecessary on Windows-only app. Rejected.

**Feature flag required**: Add `Win32_System_Threading` to `windows-sys` features in `Cargo.toml`.

**Caveat**: `ERROR_ALREADY_EXISTS` is also set on success when the object already existed — we check it immediately after `CreateMutexW`. The handle must remain bound (not dropped) for the program's lifetime.

---

## Decision 2: Lifecycle Tracking with `std::process::Child`

**Decision**: Store `Vec<std::process::Child>` on the main thread. On "Stop All", iterate and call `child.kill()` on each, ignoring errors.

**Rationale**:
- `Child` is `Send + Sync` — safe to store
- `Child::kill()` on Windows calls `TerminateProcess` — immediate, sufficient for sim rig apps
- `Child::kill()` may return `Err` if the process already exited (Windows behaviour per Rust issue #112423); `let _ = child.kill()` silently ignores this — correct behaviour
- `launched.clear()` drops all `Child` handles; on Windows there is no zombie-process concern

**On startup vs. on USB connect**: Both call `launch_app(...)` which now returns `Option<Child>`. Callers push `Some(child)` into `Vec<Child>`. The main thread owns the vec; USB events arrive via `try_recv()` on the same main thread — no cross-thread sharing needed.

**Why not store PIDs (u32) instead of Child**:
- Storing PIDs would require calling `OpenProcess` + `TerminateProcess` via windows-sys
- `Child::kill()` does this for us with a safe Rust API
- Simpler to use stdlib

**Alternatives considered**:
- `Arc<Mutex<Vec<u32>>>` with TerminateProcess: More complex, no benefit since all launch calls and all kill calls happen on main thread. Rejected.

---

## Decision 3: Launchable Abstraction — Struct + Const Slice

**Decision**: Introduce a `Launchable` struct in a new `src/launchable.rs` file. Define a `const LAUNCHABLES: &[Launchable]` array in `src/main.rs`. All per-device behaviour (USB watcher, tray menu item, startup launch, lifecycle tracking) is derived from iterating this array.

**Struct fields**:
```rust
pub struct Launchable {
    pub display_name: &'static str,   // Human name shown in notifications and tray
    pub exe_path:     &'static str,   // Full path to the executable to spawn
    pub process_name: &'static str,   // Filename used to detect running instance
    pub args:         &'static [&'static str],  // CLI args (empty for direct launches)
    pub usb_vid:      Option<u16>,    // USB vendor ID; None = no hotplug trigger
    pub usb_pid:      Option<u16>,    // USB product ID; None = no hotplug trigger
}
```

**Why a struct (not a trait)**:
- All launchables follow the same pattern; there is no per-device behaviour variation
- A trait would add runtime dispatch overhead and boilerplate for no gain
- A const array of structs is zero-cost and supports compile-time enumeration

**Adding a new device**: Add one `Launchable { ... }` entry to the `LAUNCHABLES` array in `main.rs`. Nothing else changes.

**Alternatives considered**:
- Trait object `Box<dyn Launchable>`: Dynamic dispatch, heap allocation, unnecessary complexity. Rejected.
- Config file (TOML/JSON): Runtime parsing adds dependencies and failure modes. Out of scope for this feature. Rejected.
- Keep current constants in main.rs: Does not scale; requires editing four separate locations (constants, tray, USB watchers, event handlers) per new device. Rejected.

---

## Decision 4: `tray::build` Signature Update

**Decision**: Change `tray::build` to accept a slice of display names and return `(TrayIcon, Vec<MenuId>, MenuId, MenuId)` — one `MenuId` per launchable, plus "Stop All Launched Apps" and "Exit".

**Rationale**: The tray module should not depend on the `Launchable` type (keeps coupling low). Passing `&[&str]` (just display names) keeps `tray.rs` independent of `launchable.rs`.

**Menu order**: [Launch X for each launchable in order] | "Stop All Launched Apps" | "Exit"

**Menu ID mapping in main.rs**: Match `event.id` against `item_ids[i]` for each index `i`, then dispatch to `LAUNCHABLES[i]`.

---

## Decision 5: `launch_app` Return Type Change

**Decision**: Change `launcher::launch_app` to return `Option<std::process::Child>`.

- Returns `Some(child)` when the process is successfully spawned
- Returns `None` when skipped (already running, not found, or spawn error)

**Callers** collect `Some` values into `Vec<Child>` for lifecycle tracking. Existing call sites where tracking is not needed can use `let _ = launch_app(...)`.
