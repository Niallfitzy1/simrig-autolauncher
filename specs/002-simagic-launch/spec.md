# Feature Specification: Simagic Alpha Base Detection and SimPro Launch

**Feature Branch**: `002-simagic-launch`
**Created**: 2026-03-08
**Status**: Draft
**Input**: User description: "Next lets build the detection of the simagic alpha base, and launch simpro software when it's initially connected"

## User Scenarios & Testing *(mandatory)*

### User Story 1 — SimPro Launches Automatically on Device Connection (Priority: P1)

A sim rig user plugs in their Simagic Alpha Base wheel base via USB. Without any manual
action, SimPro software opens on their PC within a few seconds. The user can immediately
start using their wheel base without hunting for the SimPro shortcut or remembering to
launch it themselves.

**Why this priority**: This is the entire value of the feature. If only one thing works,
it must be this.

**Independent Test**: With the application running in the tray and SimPro not already
open, plug in the Simagic Alpha Base USB cable and confirm SimPro launches automatically
within 5 seconds.

**Acceptance Scenarios**:

1. **Given** the application is running and SimPro is not open, **When** the Simagic
   Alpha Base is plugged into any USB port, **Then** SimPro launches automatically
   within 5 seconds.
2. **Given** SimPro is already running, **When** the Simagic Alpha Base is plugged in,
   **Then** SimPro is NOT launched a second time (no duplicate instances).
3. **Given** the Simagic Alpha Base is already connected when the application starts,
   **When** the application launches, **Then** SimPro is NOT launched (only new
   connection events trigger a launch).
4. **Given** the application is running, **When** the Simagic Alpha Base is unplugged
   and then replugged, **Then** SimPro launches again on the replug.

---

### Edge Cases

- What if SimPro is already running when the device is connected? The application MUST
  NOT launch a second instance.
- What if the device is already connected at application startup? The application MUST
  NOT treat this as a new connection event.
- What if the USB cable is briefly disconnected and reconnected? The application SHOULD
  launch SimPro again on reconnection, as this is indistinguishable from an intentional
  replug.
- What if SimPro is still in the process of starting when a second connection event
  fires? The application MUST NOT open a second instance while SimPro is already
  launching.
- What if the application does not have sufficient permissions to launch SimPro? A
  notification MUST inform the user of the failure.
- What if SimPro is not found at the default installation path? A notification MUST
  inform the user rather than silently failing.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST detect when the Simagic Alpha Base USB device is
  connected to any port on the PC.
- **FR-002**: On detecting a new Simagic Alpha Base connection event, the application
  MUST launch SimPro if SimPro is not already running.
- **FR-003**: The application MUST NOT launch SimPro if SimPro is already running at
  the time the device is connected.
- **FR-004**: The application MUST NOT treat a device that was already connected at
  application startup as a new connection event.
- **FR-005**: The application MUST launch SimPro from its default installation path
  without requiring any user configuration.
- **FR-006**: If SimPro cannot be found at the default path, the application MUST
  display a notification informing the user.

### Key Entities

- **USB Device**: The Simagic Alpha Base, identified by its unique hardware identifiers.
  Attributes: connection state (connected / disconnected).
- **Managed Application**: SimPro. Attributes: default executable path, running state
  (running / not running).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: SimPro opens within 5 seconds of the Simagic Alpha Base USB cable being
  plugged in, 100% of the time under normal operating conditions.
- **SC-002**: Zero duplicate SimPro instances are ever launched by the application
  across any number of plug/unplug cycles.
- **SC-003**: A user with SimPro at the default install path experiences fully automatic
  launch with zero configuration steps required.
- **SC-004**: When SimPro cannot be found at the default path, the user receives a
  visible notification within 5 seconds of the device being connected.
- **SC-005**: The application continues to consume less than 30 MB of memory at idle
  after this feature is added.
