---

description: "Task list for SteamVR Auto-Launch on PSVR2 Detection"
---

# Tasks: SteamVR Auto-Launch on PSVR2 Detection

**Input**: Design documents from `specs/004-psvr2-steamvr/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, contracts/modules.md ✅, quickstart.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: Single user story (P1). Foundational phase extends `launch_app()` to
accept arguments and updates existing call sites; the user story phase wires the PSVR2
device and SteamVR into `main.rs` and `tray.rs`. No new files. No new dependencies.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1)
- Exact file paths are included in every description

---

## Phase 1: Foundational (Blocking Prerequisites)

**Purpose**: Extend `launch_app()` with an `args` parameter and update existing call sites.
This must compile cleanly before US1 work begins.

**⚠️ CRITICAL**: US1 work cannot begin until Phase 1 compiles cleanly.

- [x] T001 Extend `launch_app()` in `src/launcher.rs`:
  - Change the signature from `pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str)` to `pub fn launch_app(display_name: &str, exe_path: &str, process_name: &str, args: &[&str])`.
  - Change the spawn call from `std::process::Command::new(exe_path).spawn()` to `std::process::Command::new(exe_path).args(args).spawn()`.
  - Update the `///` rustdoc comment: add `* \`args\` — Command-line arguments passed to the spawned process; pass \`&[]\` for applications that require no arguments.` to the `# Arguments` section. Update the `# Examples` block to show a call with `&[]` (mark as `no_run`).

- [x] T002 Update all `launch_app()` call sites in `src/main.rs` to pass `&[]` as the new fourth argument:
  - The `launch_simpro_id` menu event call: `launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME, &[])`.
  - The `launch_simhub_id` menu event call: `launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME, &[])`.
  - The `simagic_rx` USB event call: `launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME, &[])`.
  - The `simhub_rx` USB event call: `launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME, &[])`.
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: `cargo build` compiles cleanly. Existing SimPro and SimHub behaviour is
fully preserved. US1 implementation can now begin.

---

## Phase 2: User Story 1 — Auto-Launch SteamVR on PSVR2 Connection (Priority: P1) 🎯 MVP

**Goal**: Plugging in the PSVR2 PC adapter automatically launches SteamVR via
`steam.exe -applaunch 250820` if it is not already running. Manual launch via tray
menu also works.

**Independent Test**: Run app → ensure SteamVR not running → plug in PSVR2 adapter →
SteamVR launch is triggered within 10 s. Right-click tray → "Launch SteamVR" → same
result. Start app with adapter already plugged in → SteamVR does NOT launch.

- [x] T003 [P] [US1] Update `src/tray.rs`:
  - Add `let launch_steamvr_item = MenuItem::new("Launch SteamVR", true, None);` after the "Launch SimHub" item.
  - Capture `let launch_steamvr_id = launch_steamvr_item.id().clone();`.
  - Append `launch_steamvr_item` to the menu between "Launch SimHub" and "Exit".
  - Change the return type from `(TrayIcon, MenuId, MenuId, MenuId)` to `(TrayIcon, MenuId, MenuId, MenuId, MenuId)`.
  - Return `(tray_icon, launch_simpro_id, launch_simhub_id, launch_steamvr_id, exit_id)`.
  - Update the `///` rustdoc comment to reflect the new menu item and updated return tuple.

- [x] T004 [US1] Wire PSVR2 and SteamVR into `src/main.rs`:
  - Add the following constants in the PSVR2/SteamVR section (after the SimHub constants):
    ```rust
    // PSVR2 PC adapter — launches SteamVR
    const PSVR2_VID: u16 = 0x054C;
    const PSVR2_PID: u16 = 0x0CDE;
    const STEAM_PATH: &str = r"C:\Program Files (x86)\Steam\steam.exe";
    const STEAMVR_PROCESS_NAME: &str = "vrserver.exe";
    const STEAMVR_ARGS: &[&str] = &["-applaunch", "250820"];
    ```
  - Update the `tray::build()` destructuring from `let (_tray_icon, launch_simpro_id, launch_simhub_id, exit_id)` to `let (_tray_icon, launch_simpro_id, launch_simhub_id, launch_steamvr_id, exit_id)`.
  - Add `let psvr2_rx = usb::start_watcher(PSVR2_VID, PSVR2_PID, "psvr2");` after the existing `simhub_rx` line.
  - In the menu event block, add `else if event.id == launch_steamvr_id { launcher::launch_app("SteamVR", STEAM_PATH, STEAMVR_PROCESS_NAME, STEAMVR_ARGS); }` before the `exit_id` branch.
  - After the `simhub_rx` USB event check, add: `if psvr2_rx.try_recv().is_ok() { launcher::launch_app("SteamVR", STEAM_PATH, STEAMVR_PROCESS_NAME, STEAMVR_ARGS); }`.
  - `cargo build` MUST succeed with zero errors after this task.

**Checkpoint**: User Story 1 is fully functional. Validate against
`specs/004-psvr2-steamvr/quickstart.md` Scenarios 1–6 before proceeding.

---

## Phase 3: Polish & Cross-Cutting Concerns

- [x] T005 [P] Run `cargo fmt` — apply formatting to all files in `src/`.
- [x] T006 [P] Run `cargo clippy -- -D warnings` — fix every warning.
- [x] T007 Run `cargo doc --no-deps` — confirm zero warnings.
- [ ] T008 Perform manual validation per `specs/004-psvr2-steamvr/quickstart.md`:
  - Scenario 1: Plug in PSVR2 adapter → SteamVR launch triggered within 10 s.
  - Scenario 2: SteamVR already running → plug in adapter → no second instance, notification shown.
  - Scenario 3: Adapter plugged in before app starts → SteamVR does NOT launch.
  - Scenario 4: `steam.exe` renamed → plug in adapter → "not found" notification.
  - Scenario 5: Right-click tray → "Launch SteamVR" → launches or notifies already running.
  - Scenario 6: Simagic and SimHub devices still trigger their respective apps (regression).

---

## Dependencies & Execution Order

### Phase Dependencies

- **Foundational (Phase 1)**: T001 then T002 (sequential — T002 needs T001's new signature).
- **US1 (Phase 2)**: Depends on Phase 1 checkpoint. T003 [P] can run parallel to T002 (different file). T004 depends on T003.
- **Polish (Phase 3)**: Depends on Phase 2. T005 and T006 are parallel.

### Parallel Opportunities

```
T001: Extend src/launcher.rs ──► T002: Fix call sites in src/main.rs ─┐
T003: Update src/tray.rs [P] ───────────────────────────────────────── ┴─► T004: Wire PSVR2 in src/main.rs

T005: cargo fmt    ─┐
T006: cargo clippy ─┴─► T007: cargo doc ──► T008: manual validation
```

Note: T003 can start as soon as T001 is done (tray.rs has no dependency on main.rs).

---

## Implementation Strategy

### Single Pass

1. Phase 1: T001 → T002 (build checkpoint — both apps still work)
2. Phase 2: T003 in parallel with or just after T002, then T004 (build + manual checkpoint)
3. Phase 3: T005 + T006 → T007 → T008

---

## Notes

- `STEAMVR_ARGS` is `&["-applaunch", "250820"]` — 250820 is SteamVR's Steam App ID.
- `STEAMVR_PROCESS_NAME` is `"vrserver.exe"` — the SteamVR runtime process present throughout a session. If SteamVR fails the "already running" check, confirm this process name in Task Manager while SteamVR is open.
- Passing `&[]` to `.args()` is a no-op in `std::process::Command` — existing SimPro/SimHub behaviour is unchanged.
