---

description: "Task list for Simagic Alpha Base Detection and SimPro Launch"
---

# Tasks: Simagic Alpha Base Detection and SimPro Launch

**Input**: Design documents from `specs/002-simagic-launch/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/modules.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: Single user story (P1). Foundation phase establishes both new modules
before wiring them into `main.rs`.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1)
- Exact file paths are included in every description

---

## Phase 1: Setup

**Purpose**: Add the new dependency and create module stubs.

- [x] T001 Add `nusb = "0.2"` to `[dependencies]` in `Cargo.toml`
- [x] T002 Add `"Win32_System_ToolHelper"` to the `features` list of the existing `windows-sys` entry in `Cargo.toml` (needed for process enumeration)
- [x] T003 [P] Create `src/usb.rs` as an empty module file (`// usb module`)
- [x] T004 [P] Create `src/launcher.rs` as an empty module file (`// launcher module`)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Implement both new modules fully before wiring into `main.rs`.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [x] T005 Implement `src/usb.rs`:
  - Define `const SIMAGIC_ALPHA_BASE_VID: u16 = 0x0483;` and `const SIMAGIC_ALPHA_BASE_PID: u16 = 0x0522;` as private constants.
  - Define a public `start_watcher()` function that:
    1. Calls `nusb::list_devices()` to snapshot all matching devices already connected (by VID+PID) into a `HashSet` keyed on `DeviceInfo::id()`.
    2. Calls `nusb::watch_devices()` to obtain a blocking event iterator.
    3. Spawns a `std::thread::spawn` closure that iterates the watch, and for each `nusb::hotplug::HotplugEvent::Connected(info)` where `info.vendor_id() == VID && info.product_id() == PID && !known_at_start.contains(&info.id())`, sends `()` over an `std::sync::mpsc::Sender<()>`.
    4. Returns the `std::sync::mpsc::Receiver<()>`.
  - Errors from `list_devices` or `watch_devices` MUST be handled with `eprintln!` and graceful exit of the thread (not a panic).
  - Add module-level `//!` doc and `///` rustdoc to `start_watcher()` with `# Returns` and `# Panics` sections.

- [x] T006 [P] Implement `src/launcher.rs`:
  - Define `const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";` and `const SIMPRO_PROCESS_NAME: &str = "simpro.exe";` as private constants.
  - Define a public `is_running(process_name: &str) -> bool` function that:
    1. Calls `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)` via `windows_sys::Win32::System::ToolHelper`.
    2. Iterates with `Process32FirstW` / `Process32NextW` using a zeroed `PROCESSENTRY32W` with `dwSize` set to `size_of::<PROCESSENTRY32W>() as u32`.
    3. Converts each `szExeFile` field (null-terminated `[u16; 260]`) to a `String` and compares case-insensitively to `process_name`.
    4. Returns `true` on match, `false` on no match or any OS error.
  - Define a public `launch_simpro()` function that:
    1. Calls `is_running(SIMPRO_PROCESS_NAME)` and returns immediately if `true`.
    2. Checks `std::path::Path::new(SIMPRO_PATH).exists()` and if false, calls `notification::send_notification("SimPro not found", "SimPro could not be found at the configured path.")` and returns.
    3. Calls `std::process::Command::new(SIMPRO_PATH).spawn()` and on error calls the same notification with the error message.
  - Add `//!` module doc and `///` rustdoc to both public functions.

**Note on T006**: `launch_simpro()` calls `notification::send_notification()` — this requires adding a second public function to `src/notification.rs` (see T007).

- [x] T007 [P] Add `pub fn send_notification(summary: &str, body: &str)` to `src/notification.rs`:
  - Mirrors the existing `send_hello()` implementation but takes `summary` and `body` as parameters.
  - Add `///` rustdoc with `# Arguments` and `# Examples` sections.
  - Update the existing `send_hello()` to call `send_notification("Hello", "Hello from SimRig Auto Launcher!")` to avoid duplication (constitution principle II).

**Checkpoint**: After T005–T007, `cargo build` must succeed with all three modules compiling cleanly.

---

## Phase 3: User Story 1 — Auto-Launch SimPro on Device Connection (Priority: P1) 🎯 MVP

**Goal**: Plugging in the Simagic Alpha Base automatically launches SimPro if it is not
already running.

**Independent Test**: Run the app → close SimPro → plug in device → SimPro launches
within 5 seconds. Unplug, replug → launches again. Start app with device already plugged
in → SimPro does NOT launch.

- [x] T008 [US1] Wire new modules into `src/main.rs`:
  1. Add `mod usb;` and `mod launcher;` declarations alongside the existing `mod` declarations.
  2. Call `let usb_rx = usb::start_watcher();` before the event loop.
  3. Inside the event loop, after the `MenuEvent` check, add:
     ```rust
     if usb_rx.try_recv().is_ok() {
         launcher::launch_simpro();
     }
     ```

**Checkpoint**: User Story 1 is fully functional and independently testable.

---

## Phase 4: Polish & Cross-Cutting Concerns

- [x] T009 [P] Run `cargo fmt` and fix any formatting changes in `src/`.
- [x] T010 [P] Run `cargo clippy -- -D warnings` and fix every warning.
- [x] T011 Run `cargo doc --no-deps` and confirm zero warnings.
- [ ] T012 Perform manual validation per `specs/002-simagic-launch/quickstart.md`:
  - Happy path: close SimPro → plug in device → SimPro launches within 5 s.
  - No-duplicate: SimPro already running → plug in device → no second instance.
  - Startup suppression: device already plugged → launch app → SimPro does NOT open.
  - Missing path: rename SimPro.exe → plug in device → notification appears.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies. T003 and T004 are parallel; T001 and T002 are parallel.
- **Foundational (Phase 2)**: Depends on Phase 1. T005, T006, and T007 are all parallel
  (different files). T006 depends on T007 being planned but not yet compiled — both can
  be written in parallel since T007 adds to `notification.rs` and T006 references it.
- **US1 (Phase 3)**: Depends on Phase 2 fully compiling (checkpoint passed).
- **Polish (Phase 4)**: Depends on Phase 3. T009 and T010 are parallel.

### Parallel Opportunities

```bash
# Phase 1:
T001: Add nusb to Cargo.toml
T002: Add Win32_System_ToolHelper feature to windows-sys
T003: Create src/usb.rs stub
T004: Create src/launcher.rs stub

# Phase 2 — all three files are independent:
T005: Implement src/usb.rs
T006: Implement src/launcher.rs
T007: Update src/notification.rs

# Phase 4:
T009: cargo fmt
T010: cargo clippy
```

---

## Implementation Strategy

### MVP (Single pass)

1. Phase 1: Setup (T001–T004)
2. Phase 2: Foundational (T005–T007) — build checkpoint
3. Phase 3: Wire into main.rs (T008)
4. Phase 4: Polish (T009–T012)

---

## Notes

- `is_running()` uses `unsafe` Windows API calls — keep the unsafe block minimal and
  clearly commented.
- `PROCESSENTRY32W.dwSize` MUST be set before calling `Process32FirstW`, otherwise the
  OS call fails silently.
- `szExeFile` is a null-terminated `[u16; 260]` array; truncate at the first `0u16`
  before converting to compare against `process_name`.
- The `usb_rx` channel is unbounded — rapid plug/unplug events will queue; `launch_simpro()`
  drains each one but the `is_running()` check inside prevents duplicate launches.
