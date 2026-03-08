# Module Contracts: SteamVR Auto-Launch on PSVR2

---

## `launcher` module — `src/launcher.rs`

### `launch_app` (updated signature)

```
pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str, args: &[&str])
```

**Was**: `pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str)`

**Change**: Adds `args: &[&str]` — a slice of command-line arguments passed to the
spawned process. Existing callers (SimPro, SimHub) pass `&[]`; SteamVR passes
`&["-applaunch", "250820"]`.

**Behaviour** (unchanged except for arg forwarding):
- Calls `is_running(process_name)`; if true, notifies "already running" and returns.
- Checks `exe_path` exists on disk; if not, notifies "not found" and returns.
- Notifies "launching", then spawns `exe_path` with `args` appended.
- On spawn failure, notifies with the OS error.

---

## `tray` module — `src/tray.rs`

### `build` (updated return type)

```
pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId, MenuId)
```

**Was**: `pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId)`

**Change**: Returns a fourth `MenuId` for the new "Launch SteamVR" menu item.
Menu order: "Launch SimPro" | "Launch SimHub" | "Launch SteamVR" | "Exit".

---

## `main.rs` — new device constants

```rust
// PSVR2 PC adapter — launches SteamVR
const PSVR2_VID: u16 = 0x054C;
const PSVR2_PID: u16 = 0x0CDE;
const STEAM_PATH: &str = r"C:\Program Files (x86)\Steam\steam.exe";
const STEAMVR_PROCESS_NAME: &str = "vrserver.exe";
const STEAMVR_ARGS: &[&str] = &["-applaunch", "250820"];
```

All other modules (`usb`, `notification`) are unchanged.
