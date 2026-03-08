//! Desktop notification support for SimRig Auto Launcher.

/// Sends a desktop toast notification with the given summary and body.
///
/// On Windows this appears in the system notification centre. Errors are silently
/// discarded — a failure to notify does not affect application stability.
///
/// # Arguments
///
/// * `summary` — The notification title (bold text).
/// * `body` — The notification body text.
///
/// # Examples
///
/// ```no_run
/// autolauncher::notification::send_notification("Hello", "World");
/// ```
pub fn send_notification(summary: &str, body: &str) {
    let _ = notify_rust::Notification::new()
        .summary(summary)
        .body(body)
        .show();
}
