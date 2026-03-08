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

// PSVR2 PC adapter — launches SteamVR
const PSVR2_VID: u16 = 0x054C;
const PSVR2_PID: u16 = 0x0CDE;
const STEAM_PATH: &str = r"C:\Program Files (x86)\Steam\steam.exe";
const STEAMVR_PROCESS_NAME: &str = "vrserver.exe";
const STEAMVR_ARGS: &[&str] = &["-applaunch", "250820"];

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("SimRig Auto Launcher starting");

    let (_tray_icon, launch_simpro_id, launch_simhub_id, launch_steamvr_id, exit_id) =
        tray::build();
    let simagic_rx = usb::start_watcher(SIMAGIC_VID, SIMAGIC_PID, "simagic");
    let simhub_rx = usb::start_watcher(SIMHUB_CONTROLLER_VID, SIMHUB_CONTROLLER_PID, "simhub");
    let psvr2_rx = usb::start_watcher(PSVR2_VID, PSVR2_PID, "psvr2");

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
                launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME, &[]);
            } else if event.id == launch_simhub_id {
                launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME, &[]);
            } else if event.id == launch_steamvr_id {
                launcher::launch_app("SteamVR", STEAM_PATH, STEAMVR_PROCESS_NAME, STEAMVR_ARGS);
            } else if event.id == exit_id {
                break;
            }
        }

        if simagic_rx.try_recv().is_ok() {
            launcher::launch_app("SimPro", SIMPRO_PATH, SIMPRO_PROCESS_NAME, &[]);
        }

        if simhub_rx.try_recv().is_ok() {
            launcher::launch_app("SimHub", SIMHUB_PATH, SIMHUB_PROCESS_NAME, &[]);
        }

        if psvr2_rx.try_recv().is_ok() {
            launcher::launch_app("SteamVR", STEAM_PATH, STEAMVR_PROCESS_NAME, STEAMVR_ARGS);
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
