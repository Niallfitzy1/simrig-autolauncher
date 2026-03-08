# Quickstart / Manual Test Guide: SimHub Auto-Launch

## Prerequisites

- SimHub Controller Remapper Bridge (arduino) available to plug in/out.
- SimHub installed at `C:\Program Files (x86)\SimHub\SimHubWPF.exe`.
- Run with `RUST_LOG=info cargo run` to see log output.

---

## Scenario 1 — Happy Path: Auto-launch on connect

1. Ensure SimHub is **not running**.
2. Ensure the controller is **not plugged in**.
3. Start the launcher (`cargo run`).
4. Confirm log: `[usb::simhub] SimHub Controller not connected at startup`.
5. Plug in the controller.
6. **Expected**: SimHub launches within 5 seconds.
7. **Expected log**: `[usb::simhub] SimHub Controller connected — signalling launcher`
8. **Expected log**: `[launcher] launching SimHub from C:\Program Files (x86)\SimHub\SimHubWPF.exe`
9. **Expected notification**: "Launching SimHub / SimHub is starting…"

---

## Scenario 2 — Already running: no duplicate instance

1. Start SimHub manually.
2. Start the launcher.
3. Plug in the controller.
4. **Expected**: SimHub does NOT open a second window.
5. **Expected notification**: "SimHub already running / SimHub is already running."

---

## Scenario 3 — Startup suppression: device already connected

1. Plug in the controller **before** starting the launcher.
2. Start the launcher.
3. Confirm log: `[usb::simhub] SimHub Controller already connected at startup — will not auto-launch`.
4. **Expected**: SimHub does NOT launch.
5. Unplug the controller, wait 2 seconds, replug.
6. **Expected**: SimHub launches (new connection after startup).

---

## Scenario 4 — SimHub not found

1. Temporarily rename `SimHubWPF.exe`.
2. Plug in the controller.
3. **Expected notification**: "SimHub not found / SimHub could not be found at the configured path."
4. Restore the file name.

---

## Scenario 5 — Manual launch via tray menu

1. Right-click the tray icon.
2. Select "Launch SimHub".
3. **Expected**: Same behaviour as Scenario 1 (launches if not running, notifies if already running).

---

## Scenario 6 — SimPro unaffected (regression check)

1. Plug in the Simagic Alpha Base wheel base.
2. **Expected**: SimPro launches (existing behaviour unchanged).
3. Both SimPro and SimHub watcher logs should appear without interference.
