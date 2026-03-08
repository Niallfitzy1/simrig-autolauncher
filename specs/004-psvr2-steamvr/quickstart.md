# Quickstart / Manual Test Guide: SteamVR Auto-Launch on PSVR2

## Prerequisites

- PSVR2 PC adapter (USB-C) available to plug in/out.
- Steam installed at `C:\Program Files (x86)\Steam\steam.exe` with SteamVR (App ID 250820) installed.
- Run with `RUST_LOG=info cargo run` to see log output.

---

## Scenario 1 — Happy Path: Auto-launch on connect

1. Ensure SteamVR is **not running**.
2. Ensure the PSVR2 adapter is **not plugged in**.
3. Start the launcher (`cargo run`).
4. Confirm log: `[usb::psvr2] device not connected at startup`.
5. Plug in the PSVR2 adapter.
6. **Expected**: SteamVR launch is triggered within 10 seconds.
7. **Expected log**: `[usb::psvr2] device connected — signalling launcher`
8. **Expected log**: `[launcher] launching SteamVR from C:\Program Files (x86)\Steam\steam.exe`
9. **Expected notification**: "Launching SteamVR / SteamVR is starting…"

---

## Scenario 2 — Already running: no duplicate instance

1. Start SteamVR manually.
2. Start the launcher.
3. Plug in the PSVR2 adapter.
4. **Expected**: SteamVR does NOT open a second instance.
5. **Expected notification**: "SteamVR already running / SteamVR is already running."

---

## Scenario 3 — Startup suppression: adapter already connected

1. Plug in the PSVR2 adapter **before** starting the launcher.
2. Start the launcher.
3. Confirm log: `[usb::psvr2] device already connected at startup — will not auto-launch`.
4. **Expected**: SteamVR does NOT launch.
5. Unplug the adapter, wait 2 seconds, replug.
6. **Expected**: SteamVR launch is triggered (new connection after startup).

---

## Scenario 4 — Steam not found

1. Temporarily rename `steam.exe`.
2. Plug in the PSVR2 adapter.
3. **Expected notification**: "SteamVR not found / SteamVR could not be found at the configured path."
4. Restore the file name.

---

## Scenario 5 — Manual launch via tray menu

1. Right-click the tray icon.
2. Select "Launch SteamVR".
3. **Expected**: Same behaviour as Scenario 1 (launches if not running, notifies if already running).

---

## Scenario 6 — Regression: SimPro and SimHub unaffected

1. Plug in Simagic Alpha Base → SimPro launches as before.
2. Plug in SimHub Controller → SimHub launches as before.
3. All three watcher logs appear independently without interference.
