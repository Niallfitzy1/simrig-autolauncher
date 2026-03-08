# Research: System Tray Hello World

**Branch**: `001-tray-hello-world`
**Date**: 2026-03-08

---

## Decision 1: System Tray Library

**Decision**: Use `tray-icon` v0.21.3

**Rationale**: Matches the user's explicit choice. Provides `TrayIconBuilder`, `TrayIcon`,
`Icon`, and `Menu` (via re-exported `muda` crate). Supports Windows natively. No winit/tao
required — on Windows a Win32 message pump on the main thread is sufficient.

**Key API surface**:
- `TrayIconBuilder::new().with_menu(...).with_tooltip(...).with_icon(...).build()` — creates
  the tray icon.
- `MenuEvent::receiver().try_recv()` — polls for menu item clicks inside the event loop.
- `TrayIconEvent::receiver().try_recv()` — polls for raw tray icon interactions.
- Menu items are built using the re-exported `muda` types: `Menu`, `MenuItem`, `PredefinedMenuItem`.

**Alternatives considered**: `systray` (unmaintained), `winit`+custom (heavier dependency).

---

## Decision 2: Desktop Notification Library

**Decision**: Use `notify-rust` v4.12.0

**⚠ Crate name correction**: The feature description referenced `https://crates.io/crates/notify`,
which is a **filesystem watcher** library, not a desktop notification library. This is a
common naming confusion. `notify-rust` is the correct crate for sending toast/desktop
notifications on Windows.

**Rationale**: `notify-rust` v4.12.0 provides a simple, cross-platform notification API
with Windows support via `tauri-winrt-notification`. Minimal API:

```rust
Notification::new()
    .summary("Hello")
    .body("Hello from SimRig Auto Launcher!")
    .show()
    .unwrap();
```

**Limitations on Windows**: Actions, hints, urgency levels, and timeouts are not supported.
Only `summary()` and `body()` are guaranteed to work. This is sufficient for "Print Hello".

**Alternatives considered**: `windows` crate (heavy, full WinRT bindings), raw Win32 API
(requires unsafe), `winrt-notification` (unmaintained).

---

## Decision 3: Event Loop

**Decision**: Implement a minimal Win32 message pump using the `windows` crate's
`GetMessage`/`TranslateMessage`/`DispatchMessage` bindings, or use a simple `loop` with
`std::thread::sleep` polling `MenuEvent::receiver()`.

**Rationale**: `tray-icon` requires a Win32 message loop running on the main thread on
Windows. A polling loop with a short sleep (e.g., 16 ms ≈ 60 fps) is the simplest
approach that satisfies this requirement without pulling in `winit` (which brings in
significant extra dependencies and creates a visible window by default unless carefully
configured).

**Implementation approach**: Use the `windows` crate (feature-gated to only
`Win32_UI_WindowsAndMessaging`) for a proper `GetMessage` pump, OR use `tray-icon`'s
documented pattern of a simple polling loop. The polling loop is simpler and appropriate
for this foundation stage.

**Alternatives considered**: `winit` (unnecessary weight, no visible window needed),
`tao` (same concern).

---

## Decision 4: Project Structure for Future Extensibility

**Decision**: Organise source into feature-scoped modules from the start.

**Rationale**: The tray hello world is the foundation of an application that will grow to
include USB device detection, application launching, and configuration management. Placing
tray logic, notification logic, and future feature logic in dedicated modules prevents
`main.rs` from becoming a monolith.

**Proposed module layout**:

```
src/
├── main.rs          # Event loop + wires modules together
├── tray.rs          # TrayIcon construction and management
└── notification.rs  # Desktop notification wrapper
```

Future additions slot in without touching existing modules:
```
src/
├── usb.rs           # USB device detection (future)
├── launcher.rs      # Process/app launching (future)
└── config.rs        # Device-to-app mapping config (future)
```

---

## Dependency Summary (Cargo.toml additions)

```toml
[dependencies]
tray-icon = "0.21"
notify-rust = "4"
```

No other dependencies required for this feature.