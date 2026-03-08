# Feature Specification: SimHub Auto-Launch on Controller Connection

**Feature Branch**: `003-simhub-launch`
**Created**: 2026-03-08
**Status**: Draft
**Input**: User description: "Detect SimHub Controller Remapper Bridge (arduino) and launch SimHub software when it connects. VID: 0x8888, PID: 0x9778. SimHub at C:\Program Files (x86)\SimHub\SimHubWPF.exe"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Auto-Launch SimHub on Controller Connection (Priority: P1)

When a sim racer connects their SimHub Controller Remapper Bridge (the arduino-based USB control mapper) to their PC, SimHub should start automatically — without the user needing to remember to open it manually. This mirrors exactly how SimPro launches when the Simagic wheel base connects.

**Why this priority**: The control mapper is useless without SimHub running. Auto-launching removes a repetitive manual step every sim session.

**Independent Test**: Connect the controller to the PC → SimHub opens within 5 seconds. Fully testable with a single plug-in event.

**Acceptance Scenarios**:

1. **Given** SimHub is not running and the controller is not connected, **When** the user plugs in the SimHub Controller Remapper Bridge, **Then** SimHub launches automatically within 5 seconds.
2. **Given** SimHub is already running, **When** the user plugs in the controller, **Then** SimHub is not launched a second time and the user sees a notification confirming it is already running.
3. **Given** the controller is already connected when the launcher starts, **When** the application initialises, **Then** SimHub is NOT automatically launched (startup suppression).
4. **Given** SimHub cannot be found at its configured location, **When** the controller is connected, **Then** a desktop notification informs the user that SimHub could not be found.
5. **Given** SimHub is found but fails to start, **When** the controller is connected, **Then** a desktop notification displays the reason for the failure.

---

### Edge Cases

- What happens if the controller is unplugged and immediately replugged? SimHub should launch again on the second connection (if not already running).
- What happens if SimHub is already running when the controller is plugged in? No second instance; user is notified it is already running.
- What if the controller was connected before the launcher application started? SimHub must not launch — only new connections after startup trigger auto-launch.
- What if SimHub is not installed at the configured path? A clear notification is shown; no crash or silent failure.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST detect when the SimHub Controller Remapper Bridge (VID 0x8888, PID 0x9778) is connected while the launcher is running.
- **FR-002**: The system MUST launch SimHub automatically when a new controller connection is detected.
- **FR-003**: The system MUST suppress auto-launch for controllers that were already connected when the launcher started.
- **FR-004**: The system MUST check whether SimHub is already running before attempting to launch it, and MUST NOT open a second instance.
- **FR-005**: The system MUST notify the user when SimHub is already running and a connection event is received.
- **FR-006**: The system MUST notify the user when SimHub cannot be found at its configured location.
- **FR-007**: The system MUST notify the user when SimHub fails to launch, including the reason.
- **FR-008**: The system MUST notify the user when SimHub is starting.
- **FR-009**: The system MUST log connection, disconnection, and launch events for diagnostic purposes.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: SimHub launches within 5 seconds of the controller being connected in 100% of cases where SimHub is not already running and is installed correctly.
- **SC-002**: Zero duplicate SimHub instances are opened regardless of how many times the controller is connected in a session.
- **SC-003**: Startup suppression works in 100% of cases — connecting a controller before the launcher starts never triggers an auto-launch.
- **SC-004**: All error conditions (not found, failed to start, already running) produce a visible desktop notification within 5 seconds.

## Assumptions

- The SimHub Controller Remapper Bridge is uniquely identified by VID 0x8888 and PID 0x9778; no other device in the user's setup shares these identifiers.
- SimHub is installed at `C:\Program Files (x86)\SimHub\SimHubWPF.exe`; this path is treated as a known constant for now.
- The process name used to detect a running SimHub instance is `SimHubWPF.exe`.
- Behaviour on disconnect is logging only — SimHub is not closed when the controller is unplugged (the user may want it open for other reasons).
- This feature follows the same pattern established for SimPro / Simagic Alpha Base (Feature 002).
