# Research: Simagic Alpha Base Detection and SimPro Launch

**Branch**: `002-simagic-launch`
**Date**: 2026-03-08

---

## Decision 1: USB Hotplug Library

**Decision**: Use `nusb` v0.2.2

**Rationale**: Evaluated against `rusb` v0.9.4 — full comparison in the plan.md Library
Evaluation section. Summary: `nusb` is pure Rust with no deployment dependencies, uses
Windows-native `CM_Register_Notification` for hotplug, and its `list_devices()` +
`watch_devices()` pattern naturally solves the startup-state problem (FR-004) without
extra logic.

**Key API**:
```rust
// Capture already-connected devices at startup — used to suppress false-trigger (FR-004)
let known_at_start: HashSet<u64> = nusb::list_devices()?
    .filter(|d| d.vendor_id() == VID && d.product_id() == PID)
    .map(|d| d.id())
    .collect();

// Block on arrival/removal events (run on background thread)
let watch = nusb::watch_devices()?;
for event in watch {
    if let nusb::hotplug::HotplugEvent::Connected(info) = event {
        if info.vendor_id() == VID
            && info.product_id() == PID
            && !known_at_start.contains(&info.id())
        {
            // signal main thread to launch SimPro
        }
    }
}
```

**Alternatives considered**: `rusb` v0.9.4 (requires libusb DLL on target machine —
ruled out for deployment simplicity).

---

## Decision 2: Simagic Alpha Base USB Identifiers

**Decision**: VID/PID must be confirmed by the developer before implementation.

**How to find them**:
1. Plug in the Simagic Alpha Base.
2. Open Device Manager → Universal Serial Bus controllers.
3. Right-click the Simagic device → Properties → Details tab.
4. Select "Hardware Ids" from the dropdown.
5. The value will read `USB\VID_XXXX&PID_YYYY` — note both hex values.

**Confirmed values** (from Device Manager, Hardware Ids field):
- VID: `0x0483` (STMicroelectronics — the MCU Simagic use internally)
- PID: `0x0522`

Note: the device uses `hidusb.sys` (standard Windows HID driver). `nusb::watch_devices()`
detects at the USB bus level so no WinUSB driver is required.

```rust
const SIMAGIC_ALPHA_BASE_VID: u16 = 0x0483;
const SIMAGIC_ALPHA_BASE_PID: u16 = 0x0522;
```

---

## Decision 3: SimPro Default Installation Path

**Decision**: Hard-code the most common Windows default path; notify if not found (FR-006).

**Confirmed path**: `C:\Program Files (x86)\simpro\bin\simpro.exe`

```rust
const SIMPRO_DEFAULT_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
const SIMPRO_PROCESS_NAME: &str = "simpro.exe";
```

If the file does not exist at that path, `notify-rust` (already a dependency) is used
to notify the user — no new dependency required.

---

## Decision 4: Running-Process Detection

**Decision**: Use `windows-sys` (already a direct dependency) with the
`Win32_System_ToolHelp` feature to enumerate running processes by executable name.

**Rationale**: We already depend on `windows-sys` for the Win32 message pump. Adding
a feature flag is zero additional download cost. No new crate needed.

**Key API**:
```rust
use windows_sys::Win32::System::ToolHelper::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW,
    PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
// Walk process list, compare szExeFile to "SimPro.exe"
```

**Alternatives considered**: `sysinfo` crate (simpler API but adds ~500 KB of
transitive dependencies — unnecessary given windows-sys is already present).

---

## Decision 5: Thread Architecture

**Decision**: Background thread for USB watching; `std::sync::mpsc` channel to signal
the main thread.

**Rationale**: `nusb::watch_devices()` returns a blocking iterator. It must not run on
the main thread (which owns the Win32 message pump). A dedicated thread with an
`mpsc::Sender<()>` is the simplest correct design — no async runtime needed.

**Flow**:
```
[USB watcher thread] --mpsc::Sender--> [main thread loop]
    nusb::watch_devices()                  try_recv() → launch SimPro
```

The main loop already calls `try_recv()` for `MenuEvent`; adding a second `try_recv()`
for the USB channel adds ~1 line.

---

## Dependency Summary (Cargo.toml additions)

```toml
[dependencies]
nusb = "0.2"

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.61", features = [
    "Win32_UI_WindowsAndMessaging",
    "Win32_System_ToolHelper",   # process enumeration
] }
```
