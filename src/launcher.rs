//! Application launching for SimRig Auto Launcher.

use std::mem::size_of;

const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
const SIMPRO_PROCESS_NAME: &str = "simpro.exe";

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

/// Launches SimPro from its default installation path.
///
/// Checks whether SimPro is already running before attempting a launch. If the
/// executable cannot be found or the OS refuses to start it, a desktop notification
/// is shown to the user.
///
/// # Examples
///
/// ```no_run
/// autolauncher::launcher::launch_simpro();
/// ```
pub fn launch_simpro() {
    if is_running(SIMPRO_PROCESS_NAME) {
        log::info!("[launcher] SimPro is already running — skipping launch");
        crate::notification::send_notification(
            "SimPro already running",
            "SimPro is already running.",
        );
        return;
    }

    if !std::path::Path::new(SIMPRO_PATH).exists() {
        log::error!("[launcher] SimPro not found at {SIMPRO_PATH}");
        crate::notification::send_notification(
            "SimPro not found",
            "SimPro could not be found at the configured path. Please check your installation.",
        );
        return;
    }

    log::info!("[launcher] launching SimPro from {SIMPRO_PATH}");
    crate::notification::send_notification("Launching SimPro", "SimPro is starting…");
    if let Err(e) = std::process::Command::new(SIMPRO_PATH).spawn() {
        log::error!("[launcher] failed to launch SimPro: {e}");
        crate::notification::send_notification(
            "SimPro failed to launch",
            &format!("Could not start SimPro: {e}"),
        );
    } else {
        log::info!("[launcher] SimPro launched successfully");
    }
}
