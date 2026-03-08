---

description: "Task list for SimHub Auto-Launch on Controller Connection"
---

# Tasks: SimHub Auto-Launch on Controller Connection

**Input**: Design documents from `specs/003-simhub-launch/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, contracts/modules.md ✅, quickstart.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: Single user story (P1). Foundational phase generalises the two existing
modules so they accept parameters; the user story phase then wires the new device into
`main.rs` and `tray.rs`. No new files. No new dependencies.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1)
- Exact file paths are included in every description

---

## Phase 1: Foundational (Blocking Prerequisites)

**Purpose**: Generalise `usb::start_watcher()` and `launcher::launch_simpro()` so they
accept parameters instead of hard-coded constants. This is a prerequisite for everything
else — the codebase must compile cleanly after this phase before US1 work begins.

**⚠️ CRITICAL**: US1 work cannot begin until Phase 1 compiles cleanly.

- [x] T001 [P] Generalise `src/usb.rs`:
  - Remove private constants `SIMAGIC_ALPHA_BASE_VID` and `SIMAGIC_ALPHA_BASE_PID`.
  - Change `pub fn start_watcher() -> Receiver<()>` to `pub fn start_watcher(vid: u16, pid: u16, label: &'static str) -> Receiver<()>`.
  - Replace all internal uses of the removed constants with the `vid` and `pid` parameters.
  - Replace all log message prefixes (e.g. `"[usb]"`) with `format!("[usb::{label}]")` or `label` interpolated directly.
  - Update the rustdoc `///` comment: update `# Arguments` to document the three new params; update the `# Returns` and `# Panics` sections to reflect the new signature; keep the `# Examples` block (mark as `no_run`).

- [x] T002 [P] Generalise `src/launcher.rs`:
  - Remove private constants `SIMPRO_PATH` and `SIMPRO_PROCESS_NAME`.
  - Remove `pub fn launch_simpro()`.
  - Add `pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str)` containing the exact logic from the removed `launch_simpro()`, replacing all hard-coded "SimPro" strings in notification titles/bodies and log messages with `display_name`, and the hard-coded path/process-name constants with `exe_path`/`process_name`.
  - `is_running()` is unchanged.
  - Update the module-level `//!` doc and add `///` rustdoc to `launch_app()` with `# Arguments`, `# Examples` (`no_run`) sections.

- [x] T003 Update `src/main.rs` to restore compilation after T001 and T002:
  - Add the following private constants at the top of `main.rs` (moved from the old module internals):
    ```rust
    const SIMAGIC_VID: u16 = 0x0483;
    const SIMAGIC_PID: u16 = 0x0522;
    const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
    const SIMPRO_PROCESS_NAME: &str = "simpro.exe";
    const SIMHUB_CONTROLLER_VID: u16 = 0x8888;
    const SIMHUB_CONTROLLER_PID: u16 = 0x9778;
    const SIMHUB_PATH: &str = r"C:\Program Files (x86)\SimHub\SimHubWPF.exe";
    const SIMHUB_PROCESS_NAME: &str = "SimHubWPF.exe";
    ```
  - Update the existing `usb::start_watcher()` call to `usb::start_watcher(SIMAGIC_VID, SIMAGIC_PID, "simagic")`.
  - Update the existing `launcher::launch_simpro()` calls (menu event and USB event) to `launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME)`.
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: `cargo build` compiles cleanly. Existing SimPro / Simagic behaviour is
fully preserved. US1 implementation can now begin.

---

## Phase 2: User Story 1 — Auto-Launch SimHub on Controller Connection (Priority: P1) 🎯 MVP

**Goal**: Plugging in the SimHub Controller Remapper Bridge automatically launches SimHub
if it is not already running. Manual launch via tray menu also works.

**Independent Test**: Run app → close SimHub → plug in controller → SimHub launches within
5 s. Right-click tray → "Launch SimHub" → same result. Start app with controller already
plugged in → SimHub does NOT launch.

- [x] T004 [P] [US1] Update `src/tray.rs`:
  - Add `let launch_simhub_item = MenuItem::new("Launch SimHub", true, None);` after the existing "Launch SimPro" item.
  - Capture `let launch_simhub_id = launch_simhub_item.id().clone();`.
  - Append `launch_simhub_item` to the menu between "Launch SimPro" and "Exit".
  - Change the return type from `(TrayIcon, MenuId, MenuId)` to `(TrayIcon, MenuId, MenuId, MenuId)`.
  - Return `(tray_icon, launch_simpro_id, launch_simhub_id, exit_id)`.
  - Update the `///` rustdoc comment to reflect the new menu item and the updated return tuple.

- [x] T005 [US1] Update `src/main.rs` to wire SimHub:
  - Update the `tray::build()` destructuring from `let (_tray_icon, launch_simpro_id, exit_id)` to `let (_tray_icon, launch_simpro_id, launch_simhub_id, exit_id)`.
  - Add `let simhub_rx = usb::start_watcher(SIMHUB_CONTROLLER_VID, SIMHUB_CONTROLLER_PID, "simhub");` immediately after the existing `simagic_rx` watcher line.
  - In the menu event block, add an `else if event.id == launch_simhub_id` branch that calls `launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME)`.
  - In the USB event section, add a second check: `if simhub_rx.try_recv().is_ok() { launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME); }`.
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: User Story 1 is fully functional. Validate against
`specs/003-simhub-launch/quickstart.md` Scenarios 1–6 before proceeding.

---

## Phase 3: Polish & Cross-Cutting Concerns

- [x] T006 [P] Run `cargo fmt` — apply formatting to all files in `src/`.
- [x] T007 [P] Run `cargo clippy -- -D warnings` — fix every warning.
- [x] T008 Run `cargo doc --no-deps` — confirm zero warnings.
- [ ] T009 Perform manual validation per `specs/003-simhub-launch/quickstart.md`:
  - Scenario 1: Close SimHub → plug in controller → SimHub launches within 5 s.
  - Scenario 2: SimHub already running → plug in controller → no second instance, "already running" notification.
  - Scenario 3: Controller plugged in before app starts → app launches → SimHub does NOT open.
  - Scenario 4: SimHub exe renamed → plug in controller → "not found" notification.
  - Scenario 5: Right-click tray → "Launch SimHub" → launches or notifies already running.
  - Scenario 6: Plug in Simagic Alpha Base → SimPro still launches (regression check).

---

## Dependencies & Execution Order

### Phase Dependencies

- **Foundational (Phase 1)**: T001 and T002 are parallel (different files). T003 depends on both.
- **US1 (Phase 2)**: Depends on Phase 1 checkpoint. T004 and T005 are sequential (T005 uses the new MenuId from T004).
- **Polish (Phase 3)**: Depends on Phase 2. T006 and T007 are parallel.

### Parallel Opportunities

```
# Phase 1:
T001: Generalise src/usb.rs         ─┐
T002: Generalise src/launcher.rs    ─┴─► T003: Restore main.rs compilation

# Phase 2:
T004: Update src/tray.rs ──► T005: Wire SimHub in src/main.rs

# Phase 3:
T006: cargo fmt    ─┐
T007: cargo clippy ─┴─► T008: cargo doc ──► T009: manual validation
```

---

## Implementation Strategy

### Single Pass (MVP = entire feature)

1. Phase 1: Generalise modules — T001 + T002 in parallel, then T003 (build checkpoint)
2. Phase 2: Wire SimHub — T004 then T005 (build + manual checkpoint)
3. Phase 3: Polish — T006 + T007 in parallel, then T008, then T009

---

## Notes

- T001 and T002 can be written simultaneously (different files, no shared state).
- After T003 the build MUST be green before touching tray.rs or wiring SimHub.
- The SimHub process name is `SimHubWPF.exe` (matches the executable filename, case-sensitive for the `is_running` comparison which lowercases both sides).
- The SIMHUB_CONTROLLER_VID/PID values are in hex (`0x8888` / `0x9778`) — confirm these match `USB\VID_8888&PID_9778` from Device Manager.
