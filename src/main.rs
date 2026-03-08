#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod launcher;
mod notification;
mod tray;
mod usb;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("SimRig Auto Launcher starting");

    let (_tray_icon, launch_simpro_id, exit_id) = tray::build();
    let usb_rx = usb::start_watcher();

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
                launcher::launch_simpro();
            } else if event.id == exit_id {
                break;
            }
        }

        if usb_rx.try_recv().is_ok() {
            launcher::launch_simpro();
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
