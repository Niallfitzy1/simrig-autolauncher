# Module Contracts: SimHub Auto-Launch

These are the updated public signatures for the two modules being generalised. All other
public items remain unchanged.

---

## `usb` module — `src/usb.rs`

### `start_watcher`

```
pub fn start_watcher(vid: u16, pid: u16, label: &'static str) -> Receiver<()>
```

**Was**: `pub fn start_watcher() -> Receiver<()>` (VID/PID hard-coded as private constants)

**Change**: Accepts VID, PID, and a short human-readable label used in log output.
Private constants `SIMAGIC_ALPHA_BASE_VID` and `SIMAGIC_ALPHA_BASE_PID` are removed from
this module; callers supply the values directly.

**Behaviour** (unchanged):
- Snapshots already-connected matching devices at startup; excludes them from triggering.
- Spawns a background thread that blocks on hotplug events.
- Sends `()` on the returned `Receiver` each time a *new* matching device connects.
- Logs connect, disconnect, and startup-suppression events using `label` as a prefix.

---

## `launcher` module — `src/launcher.rs`

### `launch_app` (replaces `launch_simpro`)

```
pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str)
```

**Was**: `pub fn launch_simpro()` (path and process name hard-coded as private constants)

**Change**: Accepts the application's display name (used in notifications), its full
executable path, and the process name used to check if it is already running.
Private constants `SIMPRO_PATH` and `SIMPRO_PROCESS_NAME` are removed from this module;
callers supply the values.

**Behaviour** (unchanged):
- Calls `is_running(process_name)`; if true, sends "already running" notification and returns.
- Checks `exe_path` exists on disk; if not, sends "not found" notification and returns.
- Sends "launching" notification, then spawns the process.
- On spawn failure, sends error notification with the OS error message.
- All notification titles and log messages use `display_name`.

### `is_running` (unchanged)

```
pub fn is_running(process_name: &str) -> bool
```

No changes to signature or behaviour.

---

## `tray` module — `src/tray.rs`

### `build` (updated return type)

```
pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId)
```

**Was**: `pub fn build() -> (TrayIcon, MenuId, MenuId)`

**Change**: Returns a third `MenuId` for the new "Launch SimHub" menu item.
Menu order: "Launch SimPro" | "Launch SimHub" | "Exit".

---

## `main.rs` — device constants (new)

The following constants move from module internals into `main.rs`, co-located with the
wiring code that uses them:

```rust
// Simagic Alpha Base (wheel base)
const SIMAGIC_VID: u16 = 0x0483;
const SIMAGIC_PID: u16 = 0x0522;
const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
const SIMPRO_PROCESS_NAME: &str = "simpro.exe";

// SimHub Controller Remapper Bridge (arduino control mapper)
const SIMHUB_CONTROLLER_VID: u16 = 0x8888;
const SIMHUB_CONTROLLER_PID: u16 = 0x9778;
const SIMHUB_PATH: &str = r"C:\Program Files (x86)\SimHub\SimHubWPF.exe";
const SIMHUB_PROCESS_NAME: &str = "SimHubWPF.exe";
```
