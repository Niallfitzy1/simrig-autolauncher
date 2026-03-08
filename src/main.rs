#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod launcher;
mod notification;
mod tray;
mod usb;

// Simagic Alpha Base (wheel base) — launches SimPro
const SIMAGIC_VID: u16 = 0x0483;
const SIMAGIC_PID: u16 = 0x0522;
const SIMPRO_PATH: &str = r"C:\Program Files (x86)\simpro\bin\simpro.exe";
const SIMPRO_PROCESS_NAME: &str = "simpro.exe";

// SimHub Controller Remapper Bridge (arduino control mapper) — launches SimHub
const SIMHUB_CONTROLLER_VID: u16 = 0x8888;
const SIMHUB_CONTROLLER_PID: u16 = 0x9778;
const SIMHUB_PATH: &str = r"C:\Program Files (x86)\SimHub\SimHubWPF.exe";
const SIMHUB_PROCESS_NAME: &str = "SimHubWPF.exe";

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("SimRig Auto Launcher starting");

    let (_tray_icon, launch_simpro_id, launch_simhub_id, exit_id) = tray::build();
    let simagic_rx = usb::start_watcher(SIMAGIC_VID, SIMAGIC_PID, "simagic");
    let simhub_rx = usb::start_watcher(SIMHUB_CONTROLLER_VID, SIMHUB_CONTROLLER_PID, "simhub");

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
            if event.id == launch_simpro_id {
                launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME);
            } else if event.id == launch_simhub_id {
                launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME);
            } else if event.id == exit_id {
                break;
            }
        }

        if simagic_rx.try_recv().is_ok() {
            launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME);
        }

        if simhub_rx.try_recv().is_ok() {
            launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME);
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
