---

description: "Task list for System Tray Hello World"
---

# Tasks: System Tray Hello World

**Input**: Design documents from `specs/001-tray-hello-world/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, contracts/tray-menu.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: Tasks are grouped by user story. US1 (Print Hello) and US2 (Exit) can
only be wired after the foundational tray infrastructure is in place.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2)
- Exact file paths are included in every description

---

## Phase 1: Setup

**Purpose**: Add dependencies and create the module files.

- [x] T001 Add `tray-icon = "0.21"` and `notify-rust = "4"` to `Cargo.toml` dependencies section
- [x] T00X [P] Create `src/tray.rs` as an empty module file (just `// tray module` comment placeholder)
- [x] T00X [P] Create `src/notification.rs` as an empty module file (just `// notification module` comment placeholder)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before any user story can be implemented.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [x] T00X Implement `src/tray.rs`: define a public `build()` function that constructs a
  `tray_icon::TrayIconBuilder` with a `muda::Menu` containing two `muda::MenuItem` items
  ("Print Hello" and "Exit"), sets a tooltip of "SimRig Auto Launcher", creates the icon
  using `tray_icon::Icon::from_rgba` with a hardcoded 1×1 white RGBA pixel
  (`vec![255u8, 255, 255, 255]`, width 1, height 1), calls `.build()`, and returns a
  tuple `(TrayIcon, MenuId, MenuId)` where the two `MenuId`s identify the Print Hello and
  Exit items respectively.

- [x] T00X [P] Implement `src/notification.rs`: define a public `send_hello()` function
  that calls `notify_rust::Notification::new().summary("Hello").body("Hello from SimRig
  Auto Launcher!").show()` and discards the result (unwrap or log on error).

- [x] T00X Update `src/main.rs`: declare `mod tray;` and `mod notification;`, call
  `tray::build()` to obtain the tray icon and two menu IDs, then run an event loop using
  `loop { if let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() { /* menu
  handling goes here in T007/T008 */ } std::thread::sleep(std::time::Duration::from_millis(16)); }`.
  The tray icon variable MUST be kept alive (bound to a `let _tray_icon` variable) for the
  duration of the loop.

**Checkpoint**: After T004–T006, `cargo build` must succeed and the tray icon must appear
in the system tray when `cargo run` is executed (no menu actions wired yet).

---

## Phase 3: User Story 1 — Print Hello (Priority: P1) 🎯 MVP

**Goal**: Clicking "Print Hello" in the tray context menu shows a desktop toast
notification saying "Hello".

**Independent Test**: Run the app → right-click tray icon → click "Print Hello" → confirm
a toast notification appears within 1 second.

- [x] T00X [US1] In the `MenuEvent` handler inside the `loop` in `src/main.rs`, add a
  branch: `if event.id == print_hello_id { notification::send_hello(); }` (using the
  `print_hello_id` returned from `tray::build()`).

**Checkpoint**: User Story 1 is fully functional and independently testable.

---

## Phase 4: User Story 2 — Exit (Priority: P2)

**Goal**: Clicking "Exit" in the tray context menu terminates the application cleanly.

**Independent Test**: Run the app → right-click tray icon → click "Exit" → confirm tray
icon disappears and the process is no longer running.

- [x] T00X [US2] In the `MenuEvent` handler inside the `loop` in `src/main.rs`, add a
  second branch: `if event.id == exit_id { std::process::exit(0); }` (using the `exit_id`
  returned from `tray::build()`). This branch MUST be evaluated after the Print Hello
  branch in the same `if/else if` chain.

**Checkpoint**: User Stories 1 and 2 are both functional and independently testable.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, lint, and manual validation.

- [x] T00X [P] Add `///` rustdoc comments to all public items in `src/tray.rs`:
  - Module-level doc on the `tray` module.
  - `build()` function: one-sentence summary, `# Returns` section describing the tuple,
    `# Panics` section noting icon creation failure, `# Examples` code block.

- [x] T010 [P] Add `///` rustdoc comments to all public items in `src/notification.rs`:
  - Module-level doc on the `notification` module.
  - `send_hello()` function: one-sentence summary, `# Examples` code block.

- [x] T011 Run `cargo fmt` and commit any formatting changes in `src/`.

- [x] T012 Run `cargo clippy -- -D warnings` and fix every warning in `src/`.

- [x] T013 Run `cargo doc --no-deps` and confirm zero warnings are produced.

- [ ] T014 Perform manual validation per `specs/001-tray-hello-world/quickstart.md`:
  - Tray icon visible within 2 s of launch.
  - "Print Hello" notification appears within 1 s.
  - "Exit" removes icon and terminates process within 1 s.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately. T002 and T003 are parallel.
- **Foundational (Phase 2)**: Depends on Phase 1. T005 is parallel to T004; T006 depends
  on both T004 and T005.
- **US1 (Phase 3)**: Depends on Phase 2 completion.
- **US2 (Phase 4)**: Depends on Phase 2 completion. Can run in parallel with Phase 3 (both
  modify the same `main.rs` handler, so coordinate to avoid conflicts if working in parallel).
- **Polish (Phase 5)**: Depends on Phase 3 and Phase 4. T009 and T010 are parallel.

### Within Each User Story

- T007 (US1) and T008 (US2) both modify `src/main.rs`. Work sequentially or apply both
  changes together in one pass.

### Parallel Opportunities

```bash
# Phase 1 — run together:
T002: Create src/tray.rs stub
T003: Create src/notification.rs stub

# Phase 2 — T004 and T005 together, then T006:
T004: Implement src/tray.rs build()
T005: Implement src/notification.rs send_hello()
# Then:
T006: Update src/main.rs with loop (depends on T004, T005)

# Phase 5 — run together:
T009: Rustdoc for src/tray.rs
T010: Rustdoc for src/notification.rs
```

---

## Implementation Strategy

### MVP (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1 (T007)
4. **STOP and VALIDATE**: Right-click tray → "Print Hello" → notification appears
5. Polish (T009–T014)

### Full Delivery

1. Setup → Foundational → US1 → US2 → Polish
2. Each story independently testable before moving to the next

---

## Notes

- `[P]` tasks modify different files and have no shared dependencies — safe to run in parallel.
- The tray icon variable in `main.rs` MUST remain in scope for the entire lifetime of the
  loop; dropping it removes the icon from the tray.
- The 16 ms sleep in the event loop targets ~60 polls/sec — sufficient responsiveness with
  negligible CPU usage.
- Future menu items (device status, settings) MUST be inserted above "Exit" per the
  contract in `contracts/tray-menu.md`.
