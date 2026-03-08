//! Tray icon construction and management for SimRig Auto Launcher.

use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuId, MenuItem},
};

/// Builds the system tray icon with its context menu.
///
/// Creates a [`TrayIcon`] with one "Launch X" item per entry in `launchable_names`,
/// followed by "Stop All Launched Apps" and "Exit". Uses a white 16×16 pixel icon.
/// The returned [`MenuId`] values must be matched against [`tray_icon::menu::MenuEvent`]s
/// in the event loop.
///
/// # Arguments
///
/// * `launchable_names` — Display names for each launchable, in the order they should
///   appear in the menu. One "Launch X" item is created per entry.
///
/// # Returns
///
/// A tuple of:
/// - The active [`TrayIcon`] — MUST be kept alive (bound to a variable) for the icon to
///   remain visible in the system tray.
/// - A [`Vec<MenuId>`] with one entry per launchable, in the same order as
///   `launchable_names`. Index `i` corresponds to `launchable_names[i]`.
/// - The [`MenuId`] for the "Stop All Launched Apps" item.
/// - The [`MenuId`] for the "Exit" item.
///
/// # Panics
///
/// Panics if the icon RGBA data is invalid or if the operating system refuses to create
/// the tray icon.
///
/// # Examples
///
/// ```no_run
/// let names = &["SimPro", "SimHub", "SteamVR"];
/// let (_tray, item_ids, stop_id, exit_id) = autolauncher::tray::build(names);
/// ```
/// Returns a 16×16 RGBA icon: Black steering wheel on a white background.
fn make_tray_icon() -> Vec<u8> {
    // 1 = wheel => black
    // 2 = empty => transparent
    // 0 = background => white
    // Each row is 16 pixels; 16 rows = 256 pixels total.
    #[rustfmt::skip]
    let pixels: [u8; 256] = [
        2,2,2,0,0,0,0,0,0,0,0,0,0,2,2,2,
        2,0,0,0,0,1,1,1,1,1,1,0,0,0,0,2,
        2,0,0,0,1,1,1,1,1,1,1,1,0,0,0,2,
        0,0,0,1,1,0,0,0,0,0,0,1,1,0,0,0,
        0,0,1,1,0,0,0,0,0,0,0,0,1,1,0,0,
        0,1,1,0,0,0,0,0,0,0,0,0,0,1,1,0,
        0,1,1,1,1,0,0,0,0,0,0,1,1,1,1,0,
        0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,0,
        0,1,1,0,0,1,1,1,1,1,1,0,0,1,1,0,
        0,1,1,0,0,0,1,1,1,1,0,0,0,1,1,0,
        0,1,1,0,0,0,0,1,1,0,0,0,0,1,1,0,
        0,0,1,1,0,0,0,1,1,0,0,0,1,1,0,0,
        0,0,0,1,1,0,0,1,1,0,0,1,1,0,0,0,
        2,0,0,0,1,1,1,1,1,1,1,1,0,0,0,2,
        2,0,0,0,0,1,1,1,1,1,1,0,0,0,0,2,
        2,2,2,0,0,0,0,0,0,0,0,0,2,2,2,2,
    ];
    let mut rgba = Vec::with_capacity(256 * 4);
    for p in pixels {
        if p == 2 {
            rgba.extend_from_slice(&[0, 0, 0, 0]); // transparent
        } else if p== 1 {
            rgba.extend_from_slice(&[0, 0, 0, 255]); // black
        } else {
            rgba.extend_from_slice(&[255, 255, 255, 255]); // white
        }
    }
    rgba
}

pub fn build(launchable_names: &[&str]) -> (TrayIcon, Vec<MenuId>, MenuId, MenuId) {
    let menu = Menu::new();

    let mut item_ids: Vec<MenuId> = Vec::new();
    for name in launchable_names {
        let item = MenuItem::new(format!("Launch {name}"), true, None);
        item_ids.push(item.id().clone());
        menu.append(&item).expect("failed to append launch item");
    }

    let stop_item = MenuItem::new("Stop All Launched Apps", true, None);
    let stop_id = stop_item.id().clone();
    menu.append(&stop_item)
        .expect("failed to append Stop All Launched Apps item");

    let exit_item = MenuItem::new("Exit", true, None);
    let exit_id = exit_item.id().clone();
    menu.append(&exit_item).expect("failed to append Exit item");

    let icon = Icon::from_rgba(make_tray_icon(), 16, 16).expect("failed to create icon");

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("SimRig Auto Launcher")
        .with_icon(icon)
        .build()
        .expect("failed to build tray icon");

    (tray_icon, item_ids, stop_id, exit_id)
}
