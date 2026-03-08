# Quickstart / Manual Test Guide: QOL Improvements

## Prerequisites

- SimPro, SimHub, and SteamVR/Steam installed at configured paths.
- Run with `RUST_LOG=info cargo run` to see log output.
- Have a way to check running processes (e.g., Task Manager).

---

## Scenario 1 — Single Instance: Second launch exits cleanly

1. Start the launcher (`cargo run`). Confirm tray icon appears.
2. Start a second instance (`cargo run` in another terminal).
3. **Expected**: Second instance exits within 1 second. No second tray icon appears.
4. **Expected log (second instance)**: `[main] Another instance is already running — exiting`
5. First instance continues to function normally.

---

## Scenario 2 — Single Instance: Normal start when no instance running

1. Ensure AutoLauncher is not running.
2. Start the launcher.
3. **Expected**: Starts normally, tray icon appears, startup launches proceed.

---

## Scenario 3 — Auto-Launch on Startup: All apps launched

1. Ensure SimPro, SimHub, and SteamVR are all **not running**.
2. Start the launcher.
3. **Expected within 10 seconds**: All three apps are launched.
4. **Expected logs**:
   - `[launcher] launching SimPro from ...`
   - `[launcher] launching SimHub from ...`
   - `[launcher] launching SteamVR from ...`
5. **Expected notifications**: "Launching SimPro", "Launching SimHub", "Launching SteamVR"

---

## Scenario 4 — Auto-Launch on Startup: Already running apps not duplicated

1. Start SimPro manually.
2. Start the launcher.
3. **Expected**: SimPro is NOT launched again. SimHub and SteamVR are launched (if not running).
4. **Expected log**: `[launcher] SimPro is already running — skipping launch`

---

## Scenario 5 — Stop All Launched Apps: Terminates tracked apps

1. Start the launcher with SimPro, SimHub, SteamVR all closed.
2. Confirm all three auto-launch at startup.
3. Right-click tray → "Stop All Launched Apps".
4. **Expected**: All three apps are terminated within 5 seconds.
5. **Expected notification**: "Stopped all apps / Terminated 3 app(s) launched by AutoLauncher."
6. Verify in Task Manager: `simpro.exe`, `SimHubWPF.exe`, `vrserver.exe` are gone.

---

## Scenario 6 — Stop All: Does not terminate pre-existing processes

1. Start SimPro manually.
2. Start the launcher (SimHub and SteamVR auto-launch; SimPro is skipped as already running).
3. Right-click tray → "Stop All Launched Apps".
4. **Expected**: SimHub and SteamVR are terminated; SimPro is NOT terminated.
5. **Expected notification**: "Stopped all apps / Terminated 2 app(s) launched by AutoLauncher."

---

## Scenario 7 — Stop All: Nothing launched

1. Start the launcher with all apps already running.
2. Right-click tray → "Stop All Launched Apps".
3. **Expected notification**: "Nothing to stop / No apps were launched by AutoLauncher."

---

## Scenario 8 — Stop All: Gracefully handles already-exited process

1. Start the launcher with all apps closed (all three auto-launch).
2. Manually close SimPro from its own UI.
3. Right-click tray → "Stop All Launched Apps".
4. **Expected**: No crash or error dialog. SimHub and SteamVR are terminated. SimPro (already gone) is silently ignored.
5. **Expected notification**: Reports terminated count without error.

---

## Scenario 9 — USB hotplug still works

1. Start the launcher. Allow startup auto-launch to complete.
2. Stop all launched apps via tray.
3. Plug in Simagic Alpha Base.
4. **Expected**: SimPro launches again (USB trigger still active).
5. **Expected log**: `[usb::SimPro] device connected — signalling launcher`
6. Verify SimHub and SteamVR USB triggers still work independently.

---

## Scenario 10 — Manual tray launch still works

1. Start the launcher. Stop all launched apps.
2. Right-click tray → "Launch SimHub".
3. **Expected**: SimHub launches. The child is tracked (a subsequent "Stop All" will terminate it).

---

## Scenario 11 — Adding a new launchable (developer test)

1. Add one `Launchable { ... }` entry to `LAUNCHABLES` in `src/main.rs`.
2. `cargo build` — confirm zero errors.
3. Run the app.
4. **Expected**: A new tray item "Launch [NewApp]" appears. If USB VID/PID are provided, the USB watcher fires. Startup launches the new app if not running. "Stop All" terminates it.
5. **Confirm**: No changes were required to `src/launcher.rs`, `src/tray.rs`, or `src/usb.rs`.
