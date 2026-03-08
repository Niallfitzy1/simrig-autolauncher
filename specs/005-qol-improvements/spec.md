# Feature Specification: QOL Improvements — Launchable Abstraction, Single Instance, Startup Launch & Lifecycle Cleanup

**Feature Branch**: `005-qol-improvements`
**Created**: 2026-03-08
**Status**: Draft
**Input**: User description: "Now we move onto some QOL work. We want to: make the addition of future devices/software combinations easier by using some kind of interface to abstract launchables. We want to ensure only one instance of the tool itself can run. On start-up if a program isn't running already, we should launch it. We should track when we start something, and have a tray item to clean up anything we launched."

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Single Instance Enforcement (Priority: P1)

If the user accidentally starts a second copy of AutoLauncher, the new instance immediately exits without creating a second tray icon or interfering with the already-running instance.

**Why this priority**: Without this guard, every accidental double-launch creates duplicate watchers, duplicate tray icons, and duplicate launch notifications — directly breaking core functionality.

**Independent Test**: Launch the app, then launch it again. The second process must exit cleanly within 1 second with no second tray icon appearing.

**Acceptance Scenarios**:

1. **Given** AutoLauncher is already running, **When** a second instance is launched, **Then** the second instance exits immediately and no second tray icon appears.
2. **Given** AutoLauncher is already running, **When** a second instance is launched, **Then** the already-running instance continues to function normally.
3. **Given** AutoLauncher is not running, **When** a new instance is launched, **Then** it starts normally.

---

### User Story 2 — Auto-Launch on Startup (Priority: P2)

When AutoLauncher starts, it automatically launches every configured application that is not already running — without the user having to plug in a device or click a tray menu item.

**Why this priority**: This delivers the "fire and forget" ergonomic value of the tool. Users want their rig software ready the moment they sit down, not only after plugging in devices.

**Independent Test**: Ensure SimPro, SimHub, and SteamVR are all closed. Start AutoLauncher. All three should be launched within 10 seconds of startup, without any USB device interaction.

**Acceptance Scenarios**:

1. **Given** a configured application is not running, **When** AutoLauncher starts, **Then** that application is launched automatically within 10 seconds.
2. **Given** a configured application is already running, **When** AutoLauncher starts, **Then** that application is NOT launched again (no duplicate instance).
3. **Given** multiple configured applications are not running, **When** AutoLauncher starts, **Then** all of them are launched.
4. **Given** AutoLauncher starts and auto-launches an application, **Then** a notification is shown for each launch attempt.

---

### User Story 3 — Lifecycle Tracking and Cleanup (Priority: P3)

AutoLauncher tracks which applications it has launched during the current session, and exposes a single tray menu item that terminates all of those tracked applications at once.

**Why this priority**: Users need a clean way to shut down rig software without hunting for each individual window or process. This is "quality of life" — the tool that starts things should be able to stop them.

**Independent Test**: Launch AutoLauncher (which auto-starts apps). Right-click tray → "Stop All Launched Apps". All apps that AutoLauncher started must be terminated. Apps that were already running before AutoLauncher started must NOT be terminated.

**Acceptance Scenarios**:

1. **Given** AutoLauncher has launched one or more apps, **When** the user selects "Stop All Launched Apps" from the tray menu, **Then** all tracked apps are terminated.
2. **Given** an app was already running before AutoLauncher started, **When** the user selects "Stop All Launched Apps", **Then** that pre-existing app is NOT terminated.
3. **Given** AutoLauncher has not launched any apps, **When** the user selects "Stop All Launched Apps", **Then** a notification confirms there is nothing to stop.
4. **Given** AutoLauncher has launched apps, **When** the user manually closes one of those apps outside AutoLauncher, **Then** "Stop All Launched Apps" gracefully handles the already-gone process without error.

---

### User Story 4 — Launchable Abstraction (Priority: P4)

Adding a new device/app combination to AutoLauncher requires changing only a single, clearly defined location — a registry or configuration list of "launchables" — rather than modifying multiple files and duplicating logic.

**Why this priority**: This is an internal quality improvement that reduces developer effort for future features (e.g., adding a new wheel base or VR headset). It does not add user-visible functionality but prevents technical debt from compounding.

**Independent Test**: A developer can add a new device/app pair by adding one entry to the launchable registry. No changes to launch logic, tray construction, USB watcher setup, or event loop branching are required.

**Acceptance Scenarios**:

1. **Given** the launchable registry, **When** a new entry is added with a device VID/PID and a target application path, **Then** the app automatically gains: USB auto-launch, startup launch, tray menu item, and lifecycle tracking — with no other code changes.
2. **Given** the existing launchable registry, **When** an entry is removed, **Then** all associated behaviours (USB watcher, tray item, startup launch) are removed automatically.
3. **Given** the launchable registry, **When** the app starts, **Then** USB watchers, tray items, and startup launches are all derived from the registry — not hardcoded separately.

---

### Edge Cases

- What if an application crashes after AutoLauncher launched it — does cleanup still work gracefully?
- What if the same application is configured twice (duplicate entry) — does it launch twice?
- What if a tracked process cannot be terminated (e.g., requires admin privileges) — is the error reported clearly?
- What happens if AutoLauncher itself crashes after launching apps — are there orphan processes?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST prevent more than one instance of AutoLauncher from running simultaneously.
- **FR-002**: On startup, the system MUST automatically attempt to launch every configured application that is not already running.
- **FR-003**: On startup, the system MUST NOT launch an application that is already running.
- **FR-004**: The system MUST track which application processes it successfully launched during the current session.
- **FR-005**: The tray menu MUST include a "Stop All Launched Apps" item that terminates all tracked processes.
- **FR-006**: "Stop All Launched Apps" MUST NOT terminate processes that were already running before AutoLauncher started.
- **FR-007**: "Stop All Launched Apps" MUST handle gracefully a process that has already exited (no crash or error dialog).
- **FR-008**: The system MUST notify the user when a tracked app is terminated via the cleanup action.
- **FR-009**: Adding a new device/application combination MUST require changes in only one location (the launchable registry/configuration).
- **FR-010**: All existing per-device behaviours (USB auto-launch, manual tray launch, startup launch, notification) MUST be derived from the launchable registry, not maintained separately per device.

### Key Entities

- **Launchable**: A configured pairing of an optional USB device (VID/PID) and a target application (path, process name, launch arguments, display name). Represents one auto-launchable unit.
- **Session Launch Record**: A record of a process that AutoLauncher started during the current session, used to support lifecycle cleanup.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A second AutoLauncher instance exits within 1 second of being started when another instance is already running.
- **SC-002**: All configured applications that are not running are launched within 10 seconds of AutoLauncher startup.
- **SC-003**: "Stop All Launched Apps" terminates all AutoLauncher-started processes within 5 seconds.
- **SC-004**: Zero pre-existing processes (not started by AutoLauncher) are terminated by "Stop All Launched Apps".
- **SC-005**: Adding a new device/app pair requires editing exactly one location in the codebase, with no other files modified.
- **SC-006**: All existing device behaviours (SimPro, SimHub, SteamVR) continue to work correctly after the refactor.

## Assumptions

- "Stop All Launched Apps" does not require confirmation — it acts immediately. A notification confirms the action.
- Startup auto-launch applies to all configured launchables that have an application path defined, regardless of whether they also have a USB device trigger.
- A launchable without a USB device triggers only on startup and via the manual tray menu item (no hotplug watcher needed).
- The single-instance check uses a named OS-level synchronisation primitive (not a lock file), so it works even if the previous instance crashed.
- Lifecycle tracking persists only for the current session — it resets when AutoLauncher is restarted.
- The "Stop All Launched Apps" tray item is always visible; when nothing has been launched it shows a notification rather than being hidden.
