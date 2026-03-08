---

description: "Task list for QOL Improvements — Launchable Abstraction, Single Instance, Startup Launch & Lifecycle Cleanup"
---

# Tasks: QOL Improvements — Launchable Abstraction, Single Instance, Startup Launch & Lifecycle Cleanup

**Input**: Design documents from `specs/005-qol-improvements/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, contracts/modules.md ✅, quickstart.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: US4 (Launchable Abstraction) is technically foundational to US1–US3 and is
delivered in Phases 1–2 alongside shared infrastructure. US1 (P1), US2 (P2), US3 (P3) are
then layered on top in priority order. All US phases touch only `src/main.rs` (no file
conflicts). No new crate dependencies.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1–US4)
- Exact file paths are included in every description

---

## Phase 1: Setup

**Purpose**: New file and Cargo.toml update — both unblock all subsequent work.

- [x] T001 Create `src/launchable.rs` with the `Launchable` struct and rustdoc:
  - Add `//! Application/device configuration for SimRig Auto Launcher.` module doc.
  - Define `pub struct Launchable` with fields: `display_name: &'static str`, `exe_path: &'static str`, `process_name: &'static str`, `args: &'static [&'static str]`, `usb_vid: Option<u16>`, `usb_pid: Option<u16>`.
  - Add a `///` rustdoc comment on the struct explaining it represents one device/app pairing and that `usb_vid`/`usb_pid` are both `Some` or both `None`.

- [x] T002 [P] Add `Win32_System_Threading` to the `windows-sys` features list in `Cargo.toml`:
  - Open `[target.'cfg(windows)'.dependencies]` section.
  - Append `"Win32_System_Threading"` to the features array (needed for `CreateMutexW` in single-instance enforcement).

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Update shared module APIs (`launcher.rs`, `tray.rs`) and wire the `LAUNCHABLES`
registry into `main.rs` (the US4 abstraction work). All user-story phases depend on this
phase compiling cleanly.

**⚠️ CRITICAL**: US1–US3 work cannot begin until Phase 2 compiles cleanly.

- [x] T003 [P] Update `src/launcher.rs` — change `launch_app()` return type to `Option<std::process::Child>`:
  - Change the function signature from `pub fn launch_app(...) -> ()` (implicit) to `pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str, args: &[&str]) -> Option<std::process::Child>`.
  - Already-running path: add `return None;` after the existing notification call.
  - Not-found path: add `return None;` after the existing notification call.
  - Spawn error path: inside `Err(e)` arm, add `return None;` after the existing notification call (move `None` out of else).
  - Successful spawn path: change `} else { log::info!(...); }` to `} else { log::info!(...); return Some(child); }` where `child` is bound from `std::process::Command::new(exe_path).args(args).spawn()`.
  - Update the `///` rustdoc comment: document the `Option<Child>` return — `Some(child)` on successful spawn, `None` when skipped or failed.

- [x] T004 [P] Update `src/tray.rs` — change `build()` to accept `&[&str]` and return `(TrayIcon, Vec<MenuId>, MenuId, MenuId)`:
  - Change the signature from `pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId, MenuId)` to `pub fn build(launchable_names: &[&str]) -> (TrayIcon, Vec<MenuId>, MenuId, MenuId)`.
  - Replace the hardcoded `launch_simpro_item`, `launch_simhub_item`, `launch_steamvr_item` declarations with a loop:
    ```rust
    let mut item_ids: Vec<MenuId> = Vec::new();
    for name in launchable_names {
        let item = MenuItem::new(&format!("Launch {name}"), true, None);
        item_ids.push(item.id().clone());
        menu.append(&item).expect("failed to append launch item");
    }
    ```
  - After the loop, add `let stop_item = MenuItem::new("Stop All Launched Apps", true, None);` and `let stop_id = stop_item.id().clone();`, then `menu.append(&stop_item).expect("failed to append Stop All item");`.
  - Keep the Exit item as-is.
  - Change the return statement to `(tray_icon, item_ids, stop_id, exit_id)`.
  - Update the `///` rustdoc comment to reflect: the new parameter, the new return tuple (`Vec<MenuId>` for launchables in same order as input, `MenuId` for Stop All, `MenuId` for Exit), and the new menu order.

- [x] T005 Replace all per-device constants in `src/main.rs` with a `LAUNCHABLES` const array and add the module declaration:
  - Add `mod launchable;` to the module declarations at the top (after `mod usb;`).
  - Add `use launchable::Launchable;` import.
  - Remove ALL existing per-device constants: `SIMAGIC_VID`, `SIMAGIC_PID`, `SIMPRO_PATH`, `SIMPRO_PROCESS_NAME`, `SIMHUB_CONTROLLER_VID`, `SIMHUB_CONTROLLER_PID`, `SIMHUB_PATH`, `SIMHUB_PROCESS_NAME`, `PSVR2_VID`, `PSVR2_PID`, `STEAM_PATH`, `STEAMVR_PROCESS_NAME`, `STEAMVR_ARGS`.
  - Replace them with:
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

- [x] T006 Update USB watcher setup and tray build in `src/main.rs` to derive from `LAUNCHABLES`:
  - Replace the three hardcoded `usb::start_watcher(...)` calls with:
    ```rust
    let usb_receivers: Vec<Option<std::sync::mpsc::Receiver<()>>> = LAUNCHABLES
        .iter()
        .map(|l| {
            l.usb_vid.zip(l.usb_pid)
                .map(|(vid, pid)| usb::start_watcher(vid, pid, l.display_name))
        })
        .collect();
    ```
  - Replace the tray build call `let (_tray_icon, ...) = tray::build()` with:
    ```rust
    let names: Vec<&str> = LAUNCHABLES.iter().map(|l| l.display_name).collect();
    let (_tray_icon, item_ids, stop_id, exit_id) = tray::build(&names);
    ```
  - Remove the now-unused individual `launch_simpro_id`, `launch_simhub_id`, `launch_steamvr_id` variables.

- [x] T007 Replace the hardcoded event loop handlers in `src/main.rs` with registry-driven dispatch:
  - Replace the menu event block (currently 3 `if/else if` branches for simpro, simhub, steamvr, exit) with:
    ```rust
    if let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
        if let Some(i) = item_ids.iter().position(|id| *id == event.id) {
            let l = &LAUNCHABLES[i];
            launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args);
        } else if event.id == exit_id {
            break;
        }
    }
    ```
    Note: `stop_id` handler and `Option<Child>` tracking are added in US2/US3 phases. For
    now this restores a compiling state with the same behaviour as before.
  - Replace the three hardcoded USB `try_recv` checks with:
    ```rust
    for (i, maybe_rx) in usb_receivers.iter().enumerate() {
        if let Some(rx) = maybe_rx {
            if rx.try_recv().is_ok() {
                let l = &LAUNCHABLES[i];
                launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args);
            }
        }
    }
    ```
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: `cargo build` compiles cleanly. All three existing devices (SimPro, SimHub,
SteamVR) behave identically to before. US1–US3 implementation can now begin.

---

## Phase 3: User Story 1 — Single Instance Enforcement (Priority: P1) 🎯 MVP

**Goal**: A second AutoLauncher instance exits immediately when one is already running.

**Independent Test**: Start AutoLauncher, then start it again from a second terminal. The second
process must exit within 1 second; no second tray icon appears; the first instance continues
normally.

- [x] T008 [US1] Add `ensure_single_instance()` and call it in `src/main.rs`:
  - Add the following `fn ensure_single_instance()` function (outside `main()`, at module level):
    ```rust
    fn ensure_single_instance() -> windows_sys::Win32::Foundation::HANDLE {
        use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Global\\SimRigAutoLauncherMutex\0"
            .encode_utf16()
            .collect();
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                log::warn!("[main] another instance is already running — exiting");
                std::process::exit(0);
            }
            handle
        }
    }
    ```
  - Add `let _mutex = ensure_single_instance();` as the **first line** of `main()`, before `env_logger::Builder::...init()`.
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: User Story 1 is fully functional. Run two instances — second exits cleanly.

---

## Phase 4: User Story 2 — Auto-Launch on Startup (Priority: P2)

**Goal**: All configured apps that are not running are launched automatically when AutoLauncher starts.

**Independent Test**: Close SimPro, SimHub, and SteamVR. Start AutoLauncher. All three launch
within 10 seconds. Restart with all three running — none is double-launched.

- [x] T009 [US2] Add startup launch loop in `src/main.rs`:
  - After the `tray::build(...)` and USB watcher setup lines, add:
    ```rust
    let mut launched: Vec<std::process::Child> = Vec::new();
    log::info!("[main] running startup launch check for {} launchable(s)", LAUNCHABLES.len());
    for l in LAUNCHABLES {
        if let Some(child) = launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
            launched.push(child);
        }
    }
    ```
  - Update the menu event `launch` branch to also track the child:
    ```rust
    if let Some(i) = item_ids.iter().position(|id| *id == event.id) {
        let l = &LAUNCHABLES[i];
        if let Some(child) = launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
            launched.push(child);
        }
    }
    ```
  - Update the USB event loop to also track the child:
    ```rust
    if let Some(child) = launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
        launched.push(child);
    }
    ```
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: User Story 2 is fully functional. Startup launches all non-running apps.
Already-running apps are skipped. Existing USB hotplug and manual tray launch still work.

---

## Phase 5: User Story 3 — Lifecycle Tracking and Cleanup (Priority: P3)

**Goal**: "Stop All Launched Apps" in the tray terminates every app AutoLauncher started this
session, leaving pre-existing processes untouched.

**Independent Test**: Start AutoLauncher (all apps auto-launch). Right-click → "Stop All Launched
Apps" → all three terminate. Restart with SimPro already running → Stop All terminates only
SimHub and SteamVR, SimPro is unaffected.

- [x] T010 [US3] Add "Stop All Launched Apps" handler in the menu event block in `src/main.rs`:
  - In the menu event `if let Ok(event) = ...` block, add a new `else if` branch **before** the `exit_id` branch:
    ```rust
    } else if event.id == stop_id {
        if launched.is_empty() {
            notification::send_notification(
                "Nothing to stop",
                "No apps were launched by AutoLauncher.",
            );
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
    ```
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: User Story 3 is fully functional. Validate against quickstart.md Scenarios 5–8.
All four user stories are now complete.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T011 [P] Run `cargo fmt` — apply formatting to all files in `src/`.
- [x] T012 [P] Run `cargo clippy -- -D warnings` — fix every warning.
- [x] T013 Run `cargo doc --no-deps` — confirm zero warnings.
- [ ] T014 Perform manual validation per `specs/005-qol-improvements/quickstart.md`:
  - Scenario 1: Start app → second instance exits cleanly, no duplicate tray icon.
  - Scenario 2: Single start → starts normally.
  - Scenario 3: All apps closed → all auto-launch on startup.
  - Scenario 4: SimPro running at startup → SimPro skipped, others launch.
  - Scenario 5: Stop All → all tracked apps terminated.
  - Scenario 6: SimPro pre-existing → Stop All skips SimPro, terminates others.
  - Scenario 7: Nothing launched → Stop All shows "Nothing to stop" notification.
  - Scenario 8: Tracked app exited manually → Stop All handles gracefully, no crash.
  - Scenario 9: USB hotplug still works after startup.
  - Scenario 10: Manual tray launch still works and child is tracked.
  - Scenario 11: Adding a `Launchable` entry requires only one file change (developer test).

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: T001 then T002 in parallel (different files, no dependency between them).
- **Phase 2 (Foundational)**: Requires Phase 1. T003 and T004 are [P] (different files). T005, T006, T007 are sequential in `src/main.rs`.
- **Phase 3 (US1)**: Requires Phase 2 checkpoint. T008 is a single task touching only `main.rs`.
- **Phase 4 (US2)**: Requires Phase 2 checkpoint. T009 is a single task touching only `main.rs`.
- **Phase 5 (US3)**: Requires T009 (`launched` vec must exist). T010 adds the Stop All handler.
- **Phase 6 (Polish)**: Requires Phase 5. T011 and T012 are [P]. T013 depends on both. T014 last.

### Parallel Opportunities

```
T001: Create src/launchable.rs ─┐
T002: Update Cargo.toml [P]    ─┴─► T003: Update src/launcher.rs [P] ─┐
                                     T004: Update src/tray.rs [P]    ─┘
                                              │
                                     T005: LAUNCHABLES const in main.rs
                                              │
                                     T006: USB watchers + tray build in main.rs
                                              │
                                     T007: Event loop dispatch in main.rs
                                              │
                              T008: ensure_single_instance [US1]
                                              │
                              T009: Startup launch + Vec<Child> [US2]
                                              │
                              T010: Stop All handler [US3]
                                              │
                              T011: cargo fmt [P] ─┐
                              T012: cargo clippy [P]─┴─► T013: cargo doc ──► T014: manual validation
```

---

## Implementation Strategy

### Single Pass (Recommended)

All four user stories are tightly coupled through `main.rs`. Implement sequentially:

1. Phase 1: T001 → T002
2. Phase 2: T003 + T004 (parallel) → T005 → T006 → T007 (build checkpoint)
3. Phase 3: T008 (US1 — single instance)
4. Phase 4: T009 (US2 — startup launch + tracking foundation)
5. Phase 5: T010 (US3 — Stop All handler)
6. Phase 6: T011 + T012 → T013 → T014

### MVP (US1 only)

Stop after T008 for single-instance enforcement alone. Startup launch and cleanup can be
deferred. Compile checkpoint at end of Phase 2 confirms core abstraction (US4) works.

---

## Notes

- T003 and T004 are marked [P] because they are in different files with no mutual dependency.
- T005–T007 are sequential because they are all in `src/main.rs`.
- T008 and T009 can technically run in any order (both add to `main.rs`), but sequential is safer.
- The `_mutex` binding in T008 MUST use `_mutex` (not `_`) to keep the HANDLE alive for the process lifetime. Using bare `_` would drop it immediately.
- `launched.clear()` in T010 drops all `Child` handles — on Windows this is safe; no zombie-process concern.
- US4 (Launchable Abstraction) is delivered as foundational infrastructure in Phase 2, not as a separate user story phase, because it is a prerequisite for US2 and US3 and does not stand alone as a user-testable increment.
