//! Application launching for SimRig Auto Launcher.

use std::mem::size_of;

/// Returns `true` if a process with the given executable name is currently running.
///
/// The comparison is case-insensitive. Returns `false` on any OS error rather than
/// panicking, which is a safe default — the caller will attempt a launch and the OS
/// will handle any conflict.
///
/// # Arguments
///
/// * `process_name` — The executable filename to search for (e.g. `"simpro.exe"`).
///
/// # Examples
///
/// ```no_run
/// if autolauncher::launcher::is_running("simpro.exe") {
///     println!("SimPro is already running.");
/// }
/// ```
pub fn is_running(process_name: &str) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };

    let process_name_lower = process_name.to_lowercase();

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry) == 0 {
            CloseHandle(snapshot);
            return false;
        }

        let mut found = false;
        loop {
            // szExeFile is a null-terminated [u16; 260]. Truncate at the first null.
            let name_u16: Vec<u16> = entry
                .szExeFile
                .iter()
                .copied()
                .take_while(|&c| c != 0)
                .collect();
            let name = String::from_utf16_lossy(&name_u16).to_lowercase();

            if name == process_name_lower {
                found = true;
                break;
            }

            if Process32NextW(snapshot, &mut entry) == 0 {
                break;
            }
        }

        CloseHandle(snapshot);
        found
    }
}

/// Outcome of a [`launch_app`] call.
pub enum LaunchOutcome {
    /// The process was spawned successfully. The caller owns the child handle.
    Launched(std::process::Child),
    /// The process was already running; no action was taken.
    AlreadyRunning,
    /// The launch failed (executable not found or OS spawn error). An error
    /// notification has already been shown; the caller need not act further.
    Error,
}

/// Attempts to launch an application if it is not already running.
///
/// Performs no notifications — the caller is responsible for all user-facing
/// feedback. Error cases (not found, failed to spawn) are the exception: they
/// show a desktop notification and return [`LaunchOutcome::Error`] so the caller
/// does not need to duplicate error handling.
///
/// # Arguments
///
/// * `display_name` — Human-readable name used in log and error notification messages.
/// * `exe_path` — Full path to the executable.
/// * `process_name` — Executable filename used to detect a running instance.
/// * `args` — Command-line arguments passed to the spawned process. Use `&[]` for none.
///
/// # Examples
///
/// ```no_run
/// use autolauncher::launcher::{launch_app, LaunchOutcome};
/// match launch_app("SimPro", r"C:\Program Files (x86)\simpro\bin\simpro.exe", "simpro.exe", &[]) {
///     LaunchOutcome::Launched(child) => { /* notify, track child */ }
///     LaunchOutcome::AlreadyRunning  => { /* optionally notify */ }
///     LaunchOutcome::Error           => { /* error notification already shown */ }
/// }
/// ```
pub fn launch_app(
    display_name: &str,
    exe_path: &str,
    process_name: &str,
    args: &[&str],
) -> LaunchOutcome {
    if is_running(process_name) {
        log::info!("[launcher] {display_name} is already running — skipping launch");
        return LaunchOutcome::AlreadyRunning;
    }

    if !std::path::Path::new(exe_path).exists() {
        log::error!("[launcher] {display_name} not found at {exe_path}");
        crate::notification::send_notification(
            &format!("{display_name} not found"),
            &format!(
                "{display_name} could not be found at the configured path. Please check your installation."
            ),
        );
        return LaunchOutcome::Error;
    }

    log::info!("[launcher] launching {display_name} from {exe_path}");
    match std::process::Command::new(exe_path).args(args).spawn() {
        Err(e) => {
            log::error!("[launcher] failed to launch {display_name}: {e}");
            crate::notification::send_notification(
                &format!("{display_name} failed to launch"),
                &format!("Could not start {display_name}: {e}"),
            );
            LaunchOutcome::Error
        }
        Ok(child) => {
            log::info!("[launcher] {display_name} launched successfully");
            LaunchOutcome::Launched(child)
        }
    }
}
