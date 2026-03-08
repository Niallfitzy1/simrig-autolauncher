# Feature Specification: SteamVR Auto-Launch on PSVR2 Detection

**Feature Branch**: `004-psvr2-steamvr`
**Created**: 2026-03-08
**Status**: Draft
**Input**: User description: "Launch SteamVR if PSVR2 is detected."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Auto-Launch SteamVR on PSVR2 Connection (Priority: P1)

When a sim racer (or VR user) connects their PlayStation VR2 headset's PC adapter to the
computer, SteamVR should start automatically — without the user needing to open it manually.
This mirrors the existing behaviour for the Simagic wheel base (SimPro) and the SimHub
controller (SimHub).

**Why this priority**: SteamVR must be running before any VR content can launch. Auto-
starting it when the headset is connected removes a repetitive manual step at the start of
every VR session.

**Independent Test**: Connect the PSVR2 PC adapter → SteamVR opens within 10 seconds.
Fully testable with a single plug-in event.

**Acceptance Scenarios**:

1. **Given** SteamVR is not running and the PSVR2 adapter is not connected, **When** the user plugs in the PSVR2 PC adapter, **Then** SteamVR launches automatically within 10 seconds.
2. **Given** SteamVR is already running, **When** the user plugs in the PSVR2 adapter, **Then** SteamVR is not launched a second time and the user sees a notification confirming it is already running.
3. **Given** the PSVR2 adapter is already connected when the launcher starts, **When** the application initialises, **Then** SteamVR is NOT automatically launched (startup suppression).
4. **Given** SteamVR cannot be found at its configured location, **When** the adapter is connected, **Then** a desktop notification informs the user that SteamVR could not be found.
5. **Given** SteamVR is found but fails to start, **When** the adapter is connected, **Then** a desktop notification displays the reason for the failure.

---

### Edge Cases

- What if the PSVR2 adapter is unplugged and immediately replugged? SteamVR should launch again on the second connection (if not already running).
- What if SteamVR is already running when the adapter is plugged in? No second instance; user is notified it is already running.
- What if the adapter was connected before the launcher started? SteamVR must not launch — only new connections after startup trigger auto-launch.
- What if SteamVR is not installed? A clear notification is shown; no crash or silent failure.
- SteamVR takes longer to fully initialise than other apps — the success criterion allows up to 10 seconds for the launch trigger, not full SteamVR initialisation.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST detect when the PSVR2 PC adapter (Sony VID `0x054C`, PID `0x0CDE`) is connected while the launcher is running.
- **FR-002**: The system MUST launch SteamVR automatically when a new adapter connection is detected.
- **FR-003**: The system MUST suppress auto-launch for adapters that were already connected when the launcher started.
- **FR-004**: The system MUST check whether SteamVR is already running before attempting to launch it, and MUST NOT open a second instance.
- **FR-005**: The system MUST notify the user when SteamVR is already running and a connection event is received.
- **FR-006**: The system MUST notify the user when SteamVR cannot be found at its configured location.
- **FR-007**: The system MUST notify the user when SteamVR fails to launch, including the reason.
- **FR-008**: The system MUST notify the user when SteamVR is starting.
- **FR-009**: The system MUST log connection, disconnection, and launch events for diagnostic purposes.
- **FR-010**: The system MUST expose a "Launch SteamVR" option in the tray context menu for manual launch.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: SteamVR launch is triggered within 10 seconds of the PSVR2 adapter being connected in 100% of cases where SteamVR is not already running and is installed correctly.
- **SC-002**: Zero duplicate SteamVR instances are opened regardless of how many times the adapter is connected in a session.
- **SC-003**: Startup suppression works in 100% of cases — connecting the adapter before the launcher starts never triggers an auto-launch.
- **SC-004**: All error conditions (not found, failed to start, already running) produce a visible desktop notification within 5 seconds.

## Assumptions

- The PSVR2 PC adapter is uniquely identified by VID `0x054C` (Sony Corporation) and PID `0x0CDE`. **These values must be verified against Windows Device Manager before implementation.**
- SteamVR is launched via its Steam shortcut rather than a direct executable path. This may require a different launch mechanism to the one used for SimPro and SimHub.
- The process used to detect a running SteamVR instance will be confirmed during planning.
- Behaviour on disconnect is logging only — SteamVR is not closed when the adapter is unplugged.
- This feature follows the same detection and notification pattern established for SimPro / Simagic (Feature 002) and SimHub (Feature 003), though the launch mechanism differs.
