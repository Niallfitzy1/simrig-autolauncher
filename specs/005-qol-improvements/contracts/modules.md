# Module Contracts: QOL Improvements

---

## NEW: `launchable` module — `src/launchable.rs`

### `Launchable` struct

```rust
pub struct Launchable {
    pub display_name: &'static str,
    pub exe_path:     &'static str,
    pub process_name: &'static str,
    pub args:         &'static [&'static str],
    pub usb_vid:      Option<u16>,
    pub usb_pid:      Option<u16>,
}
```

**Purpose**: Represents a single device/application pairing. A slice of these drives all
auto-launch, USB watching, tray menu, and lifecycle tracking behaviour.

**Invariants**:
- `usb_vid` and `usb_pid` are both `Some` or both `None` — a partial USB identity is
  invalid.
- If `usb_vid`/`usb_pid` are `None`, the entry has no USB hotplug trigger; it is only
  launched on startup and via the manual tray menu item.

---

## `launcher` module — `src/launcher.rs`

### `launch_app` (updated return type)

```
pub fn launch_app(
    display_name: &str,
    exe_path: &str,
    process_name: &str,
    args: &[&str],
) -> Option<std::process::Child>
```

**Was**: `pub fn launch_app(...) -> ()` (no return value)

**Change**: Returns `Option<Child>`:
- `Some(child)` — process was successfully spawned; caller may push into lifecycle tracker.
- `None` — launch was skipped or failed (already running, path not found, or OS error).
  Appropriate notification was shown; caller need not take further action.

**Behaviour unchanged**: same "already running", "not found", "launching", and "failed"
notification paths. Only the spawn success path now returns the `Child` handle.

---

## `tray` module — `src/tray.rs`

### `build` (updated signature and return type)

```
pub fn build(launchable_names: &[&str]) -> (TrayIcon, Vec<MenuId>, MenuId, MenuId)
```

**Was**: `pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId, MenuId)` (hardcoded items)

**Change**:
- Accepts `launchable_names`: one display name per launchable, used to create "Launch X"
  menu items.
- Returns:
  - `TrayIcon` — must be kept alive.
  - `Vec<MenuId>` — one `MenuId` per launchable, in the same order as `launchable_names`.
    Item at index `i` corresponds to "Launch [launchable_names[i]]".
  - `MenuId` — for the "Stop All Launched Apps" item.
  - `MenuId` — for the "Exit" item.

**Menu order**: `[Launch X …]` | `Stop All Launched Apps` | `Exit`

---

## `main.rs` — new registry constant and startup logic

### `LAUNCHABLES` constant

```rust
const LAUNCHABLES: &[Launchable] = &[
    Launchable {
        display_name: "SimPro",
        exe_path:     r"C:\Program Files (x86)\simpro\bin\simpro.exe",
        process_name: "simpro.exe",
        args:         &[],
        usb_vid:      Some(0x0483),
        usb_pid:      Some(0x0522),
    },
    Launchable {
        display_name: "SimHub",
        exe_path:     r"C:\Program Files (x86)\SimHub\SimHubWPF.exe",
        process_name: "SimHubWPF.exe",
        args:         &[],
        usb_vid:      Some(0x8888),
        usb_pid:      Some(0x9778),
    },
    Launchable {
        display_name: "SteamVR",
        exe_path:     r"C:\Program Files (x86)\Steam\steam.exe",
        process_name: "vrserver.exe",
        args:         &["-applaunch", "250820"],
        usb_vid:      Some(0x054C),
        usb_pid:      Some(0x0CDE),
    },
];
```

### `ensure_single_instance` function

```rust
fn ensure_single_instance() -> windows_sys::Win32::Foundation::HANDLE
```

Called at the top of `main()`. If another instance is already running, logs a warning and
calls `std::process::exit(0)`. Returns the raw HANDLE which must remain bound for the
process lifetime.

### Startup launch and lifecycle tracking

```rust
let mut launched: Vec<std::process::Child> = Vec::new();
for l in LAUNCHABLES {
    if let Some(child) = launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
        launched.push(child);
    }
}
```

### "Stop All Launched Apps" handler

```rust
if event.id == stop_id {
    if launched.is_empty() {
        notification::send_notification("Nothing to stop", "No apps were launched by AutoLauncher.");
    } else {
        let count = launched.len();
        for child in &mut launched {
            let _ = child.kill();
        }
        launched.clear();
        notification::send_notification(
            "Stopped all apps",
            &format!("Terminated {count} app(s) launched by AutoLauncher."),
        );
    }
}
```

### USB watcher setup (derived from registry)

```rust
let usb_receivers: Vec<_> = LAUNCHABLES
    .iter()
    .map(|l| {
        l.usb_vid.zip(l.usb_pid).map(|(vid, pid)| {
            usb::start_watcher(vid, pid, l.display_name)
        })
    })
    .collect();
```

USB receive check in loop:

```rust
for (i, maybe_rx) in usb_receivers.iter().enumerate() {
    if let Some(rx) = maybe_rx {
        if rx.try_recv().is_ok() {
            let l = &LAUNCHABLES[i];
            if let Some(child) = launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
                launched.push(child);
            }
        }
    }
}
```

---

## `usb` module — `src/usb.rs`

Unchanged. `start_watcher(vid: u16, pid: u16, label: &'static str) -> Receiver<()>` — label
is now the display name of the launchable rather than a hardcoded device nickname.

## `notification` module — `src/notification.rs`

Unchanged.

## `Cargo.toml`

Add `Win32_System_Threading` to the `windows-sys` features list.
