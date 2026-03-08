//! Application/device configuration for SimRig Auto Launcher.

/// A configured application that AutoLauncher can start, watch for, and stop.
///
/// Each `Launchable` represents one device/application pairing. The `usb_vid` and
/// `usb_pid` fields are either both `Some` (the launchable has a USB hotplug trigger)
/// or both `None` (startup-only and manual tray launch).
pub struct Launchable {
    /// Human-readable name shown in notifications and tray menu items.
    pub display_name: &'static str,
    /// Full path to the executable to spawn.
    pub exe_path: &'static str,
    /// Executable filename used to detect whether an instance is already running.
    pub process_name: &'static str,
    /// Command-line arguments passed to the spawned process. Use `&[]` for none.
    pub args: &'static [&'static str],
    /// USB vendor ID for hotplug detection. `None` if no USB trigger is configured.
    pub usb_vid: Option<u16>,
    /// USB product ID for hotplug detection. `None` if no USB trigger is configured.
    pub usb_pid: Option<u16>,
}
