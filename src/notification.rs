//! Desktop notification support for SimRig Auto Launcher.

/// Sends a "Hello" desktop toast notification.
///
/// Displays a notification with the title "Hello" and a brief message body. On
/// Windows this appears in the system notification centre. Errors are silently
/// discarded — a failure to notify does not affect application stability.
///
/// # Examples
///
/// ```no_run
/// autolauncher::notification::send_hello();
/// ```
pub fn send_hello() {
    let _ = notify_rust::Notification::new()
        .summary("Hello")
        .body("Hello from SimRig Auto Launcher!")
        .show();
}
