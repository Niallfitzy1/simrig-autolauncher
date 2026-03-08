# Data Model: Simagic Alpha Base Detection and SimPro Launch

**Branch**: `002-simagic-launch`
**Date**: 2026-03-08

No persistent data storage is introduced by this feature. All state is held in memory
for the lifetime of the process.

## Runtime Entities

### WatchedDevice

Represents a USB device the application monitors for arrival events.

| Field | Type | Description |
|-------|------|-------------|
| `vendor_id` | `u16` | USB vendor ID (compile-time constant) |
| `product_id` | `u16` | USB product ID (compile-time constant) |

Defined as named constants in `src/usb.rs`. No heap allocation required.

### KnownAtStartup

A set of device identifiers that were already connected when the application launched.
Used to suppress SimPro launch for pre-connected devices (FR-004).

| Field | Type | Description |
|-------|------|-------------|
| (set entries) | `u64` | Opaque device IDs from `nusb::DeviceInfo::id()` |

Populated once at startup via `nusb::list_devices()`, then read-only for the lifetime
of the watcher thread.

### ManagedApp

Represents an application that is launched in response to a device event.

| Field | Type | Description |
|-------|------|-------------|
| `executable_path` | `&'static str` | Absolute path to the executable (compile-time constant) |
| `process_name` | `&'static str` | Executable filename used for running-check (e.g. `"SimPro.exe"`) |

Defined as named constants in `src/launcher.rs`.

## State Transitions

```
Device state (per VID/PID):
  [not connected] --plug in--> [connected]  → signal main thread
  [connected]     --unplug-->  [not connected]

SimPro state (checked at signal time):
  [not running] --launch()--> [launching] --OS--> [running]
  [running]     --device connected--> [running]   (no action taken)
```

## No Persistent Storage

Configuration persistence (custom paths, device mappings) is out of scope for this
feature. All constants are compiled in. Future features may introduce a config file.
