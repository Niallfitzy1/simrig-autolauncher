# Research: SteamVR Auto-Launch on PSVR2 Detection

## Decision 1: How to launch SteamVR

**Decision**: Launch via `steam.exe -applaunch 250820` where 250820 is SteamVR's Steam
App ID. Steam is at `C:\Program Files (x86)\Steam\steam.exe`.

**Rationale**: Specified directly by the user. This is the standard Steam approach for
launching a game/app by ID, and avoids needing to know the internal SteamVR executable
path. Steam handles the install location, update checks, and process lifecycle.

**Alternatives considered**:
- `steam://run/250820` URI via ShellExecuteW: Works but requires Win32 ShellExecute API
  rather than `std::process::Command`. Adds API surface with no benefit here.
- Direct `vrstartup.exe` path: Fragile — path varies by Steam library location. Rejected.

---

## Decision 2: How to detect whether SteamVR is already running

**Decision**: Check for the process `vrserver.exe`. This is SteamVR's runtime process that
runs for the entire duration of a SteamVR session.

**Rationale**: `vrserver.exe` is the canonical SteamVR runtime. It is present whenever
SteamVR is actively running and absent otherwise. Checking `steam.exe` would give false
positives (Steam may be open without SteamVR running).

**Alternatives considered**:
- `vrstartup.exe`: Only present briefly during startup; not reliable for an "is running"
  check.
- `vr_server.exe` / other names: `vrserver.exe` is the correct canonical name.

---

## Decision 3: How to extend `launch_app()` for apps with launch arguments

**Decision**: Add `args: &[&str]` as a fourth parameter to `launch_app()`. All existing
callers (SimPro, SimHub) pass `&[]`. SteamVR passes `&["-applaunch", "250820"]`.

**Rationale**: The existing `launch_app()` signature covers 95% of cases. Adding an `args`
slice is the minimum change that supports argument-based launching without duplication
(Constitution Principle II). A separate `launch_app_with_args()` would duplicate logic.

**Alternatives considered**:
- Separate `launch_steam_app(app_id: u32)` function: Rejected — duplicates the notification,
  logging, existence-check, and error-handling logic already in `launch_app()`.
- Storing args alongside device constants in `main.rs`: Accepted — `const STEAMVR_ARGS:
  &[&str] = &["-applaunch", "250820"]` lives next to the other SteamVR constants.

---

## No New Dependencies

No new crates required. `std::process::Command` supports passing args directly.
