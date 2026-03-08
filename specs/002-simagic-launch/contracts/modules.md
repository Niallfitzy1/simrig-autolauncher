# Contract: Internal Module Interfaces

**Feature**: Simagic Alpha Base Detection and SimPro Launch (`002-simagic-launch`)
**Date**: 2026-03-08

## `usb` module (`src/usb.rs`)

### Public API

```rust
/// Spawns a background thread that watches for the Simagic Alpha Base.
/// Returns a Receiver that yields () each time a new device connection is detected.
pub fn start_watcher() -> std::sync::mpsc::Receiver<()>
```

### Behaviour contract

- MUST snapshot already-connected matching devices at startup and exclude them from
  notifications (implements FR-004).
- MUST send exactly one `()` per new device arrival event matching the target VID/PID.
- MUST NOT send a signal for device removal events.
- MUST NOT panic; errors opening the watch MUST be logged and the thread exits cleanly.
- The returned `Receiver` is the only public interface — the thread is fully self-contained.

### Constants (internal)

```rust
const SIMAGIC_ALPHA_BASE_VID: u16 = 0x0483;
const SIMAGIC_ALPHA_BASE_PID: u16 = 0x0522;
```

---

## `launcher` module (`src/launcher.rs`)

### Public API

```rust
/// Returns true if an executable named `process_name` is currently running.
pub fn is_running(process_name: &str) -> bool

/// Launches SimPro from its default installation path.
/// Sends a desktop notification if SimPro cannot be found or fails to launch.
pub fn launch_simpro()
```

### Behaviour contract

- `is_running` MUST enumerate all running processes and match by executable filename
  (case-insensitive). MUST return `false` on any enumeration error rather than panicking.
- `launch_simpro` MUST check `is_running("SimPro.exe")` before launching and MUST NOT
  launch a second instance if SimPro is already running.
- `launch_simpro` MUST send a `notify-rust` notification if the executable path does
  not exist or if the OS returns a launch error.
- `launch_simpro` MUST NOT block the calling thread; it fires the process and returns.

### Constants (internal)

```rust
const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
const SIMPRO_PROCESS_NAME: &str = "simpro.exe";
```

---

## Integration in `main.rs`

```rust
let usb_rx = usb::start_watcher();

// Inside the event loop:
if usb_rx.try_recv().is_ok() {
    launcher::launch_simpro();
}
```

The USB receiver is polled on every loop iteration alongside the existing `MenuEvent`
receiver. No additional thread synchronisation is required.
