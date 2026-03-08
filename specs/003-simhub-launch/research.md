# Research: SimHub Auto-Launch on Controller Connection

## Decision 1: How to add a second USB device + launcher without duplicating code

**Decision**: Generalise `usb::start_watcher()` and `launcher::launch_app()` to accept parameters (VID, PID, display name, exe path, process name) rather than hard-coding constants inside the modules. Device-specific constants move to `main.rs`.

**Rationale**: The Simagic/SimPro implementation in Feature 002 already does exactly what this feature needs — detect a USB device by VID/PID and launch an executable if it is not running. Duplicating the modules with different constants would violate Constitution Principle II (No Duplication). Parameterising the two public functions is the minimum change required to support both devices from a single code path.

**Alternatives considered**:
- **Duplicate `usb.rs` as `usb_simhub.rs`**: Rejected — identical logic in two files violates Principle II.
- **Trait / enum dispatch**: Rejected — YAGNI (Principle I). Two function calls with different arguments is simpler and sufficient for two devices.
- **Separate `config.rs` or `devices.rs` module**: Rejected — no shared behaviour beyond constants. Keeping constants in `main.rs` alongside the wiring code is clearer.

---

## Decision 2: Tray menu structure for two manual-launch items

**Decision**: Add a second `MenuItem` ("Launch SimHub") to `tray::build()`. The function returns a third `MenuId`. `main.rs` matches both IDs and calls `launcher::launch_app()` with the appropriate parameters.

**Rationale**: Consistent with the existing "Launch SimPro" item. No sub-menus or grouping needed for two items — that would be over-engineering for the current scope (Principle I / YAGNI).

**Alternatives considered**:
- **Single "Launch All" item**: Rejected — user may want to launch only one app.
- **Sub-menu grouping**: Rejected — overkill for two items.

---

## Decision 3: Logging label for `usb::start_watcher()`

**Decision**: Add a `label: &'static str` parameter to `start_watcher()`. Used in all log messages so each watcher's output is clearly attributed (e.g., `[usb::simagic]`, `[usb::simhub]`).

**Rationale**: With two watchers running on separate threads the logs would be ambiguous without a label. This is a one-argument addition with no architectural overhead.

---

## No New Dependencies

No new crates required. All needed capabilities (USB hotplug, process enumeration, notifications, logging) are already present from Features 001 and 002.
