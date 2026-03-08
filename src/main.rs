#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod launchable;
mod launcher;
mod notification;
mod tray;
mod usb;

use launchable::Launchable;

const LAUNCHABLES: &[Launchable] = &[
    Launchable {
        display_name: "SimPro",
        exe_path: r"C:\Program Files (x86)\simpro\bin\simpro.exe",
        process_name: "simpro.exe",
        args: &[],
        usb_vid: Some(0x0483),
        usb_pid: Some(0x0522),
    },
    Launchable {
        display_name: "SimHub",
        exe_path: r"C:\Program Files (x86)\SimHub\SimHubWPF.exe",
        process_name: "SimHubWPF.exe",
        args: &[],
        usb_vid: Some(0x8888),
        usb_pid: Some(0x9778),
    },
    Launchable {
        display_name: "SteamVR",
        exe_path: r"C:\Program Files (x86)\Steam\steam.exe",
        process_name: "vrserver.exe",
        args: &["-applaunch", "250820"],
        usb_vid: Some(0x054C),
        usb_pid: Some(0x0CDE),
    },
];

fn ensure_single_instance() -> windows_sys::Win32::Foundation::HANDLE {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = "Global\\SimRigAutoLauncherMutex\0".encode_utf16().collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            log::warn!("[main] another instance is already running — exiting");
            std::process::exit(0);
        }
        handle
    }
}

fn main() {
    let _mutex = ensure_single_instance();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("SimRig Auto Launcher starting");

    let names: Vec<&str> = LAUNCHABLES.iter().map(|l| l.display_name).collect();
    let (_tray_icon, item_ids, stop_id, exit_id) = tray::build(&names);

    let usb_receivers: Vec<Option<std::sync::mpsc::Receiver<()>>> = LAUNCHABLES
        .iter()
        .map(|l| {
            l.usb_vid
                .zip(l.usb_pid)
                .map(|(vid, pid)| usb::start_watcher(vid, pid, l.display_name))
        })
        .collect();

    let mut launched: Vec<std::process::Child> = Vec::new();
    log::info!(
        "[main] running startup launch check for {} launchable(s)",
        LAUNCHABLES.len()
    );
    let mut started_names: Vec<&str> = Vec::new();
    for l in LAUNCHABLES {
        let device_present = match (l.usb_vid, l.usb_pid) {
            (Some(vid), Some(pid)) => usb::is_connected(vid, pid),
            _ => false,
        };
        if device_present
            && let launcher::LaunchOutcome::Launched(child) =
                launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args)
        {
            launched.push(child);
            started_names.push(l.display_name);
        }
    }
    if !started_names.is_empty() {
        notification::send_notification("SimRig starting", &started_names.join(", "));
    }

    // tray-icon requires the Win32 message pump to run on the main thread so
    // that right-click menus and other shell interactions are dispatched correctly.
    // PeekMessageW with PM_REMOVE drains the queue without blocking, then we
    // check our menu and USB events before sleeping briefly to avoid busy-waiting.
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };

    loop {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            if let Some(i) = item_ids.iter().position(|id| *id == event.id) {
                let l = &LAUNCHABLES[i];
                match launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args) {
                    launcher::LaunchOutcome::Launched(child) => {
                        notification::send_notification(
                            &format!("Launching {}", l.display_name),
                            &format!("{} is starting\u{2026}", l.display_name),
                        );
                        launched.push(child);
                    }
                    launcher::LaunchOutcome::AlreadyRunning => {
                        notification::send_notification(
                            &format!("{} already running", l.display_name),
                            &format!("{} is already running.", l.display_name),
                        );
                    }
                    launcher::LaunchOutcome::Error => {}
                }
            } else if event.id == stop_id {
                if launched.is_empty() {
                    notification::send_notification(
                        "Nothing to stop",
                        "No apps were launched by AutoLauncher.",
                    );
                } else {
                    let count = launched.len();
                    for child in &mut launched {
                        let _ = child.kill();
                    }
                    launched.clear();
                    notification::send_notification(
                        "Stopped all apps",
                        &format!("Terminated {count} app(s) launched by AutoLauncher."),
                    );
                }
            } else if event.id == exit_id {
                for child in &mut launched {
                    let _ = child.kill();
                }
                break;
            }
        }

        let mut usb_started: Vec<&str> = Vec::new();
        for (i, maybe_rx) in usb_receivers.iter().enumerate() {
            if let Some(rx) = maybe_rx
                && rx.try_recv().is_ok()
            {
                let l = &LAUNCHABLES[i];
                if let launcher::LaunchOutcome::Launched(child) =
                    launcher::launch_app(l.display_name, l.exe_path, l.process_name, l.args)
                {
                    launched.push(child);
                    usb_started.push(l.display_name);
                }
            }
        }
        if !usb_started.is_empty() {
            notification::send_notification("SimRig starting", &usb_started.join(", "));
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
