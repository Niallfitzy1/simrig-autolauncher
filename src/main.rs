#![windows_subsystem = "windows"]

mod notification;
mod tray;

fn main() {
    let (_tray_icon, print_hello_id, exit_id) = tray::build();

    // tray-icon requires the Win32 message pump to run on the main thread so
    // that right-click menus and other shell interactions are dispatched correctly.
    // PeekMessageW with PM_REMOVE drains the queue without blocking, then we
    // check our menu events before sleeping briefly to avoid busy-waiting.
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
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
            if event.id == print_hello_id {
                notification::send_hello();
            } else if event.id == exit_id {
                break;
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
