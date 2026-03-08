//! Tray icon construction and management for SimRig Auto Launcher.

use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuId, MenuItem},
};

/// Builds the system tray icon with its context menu.
///
/// Creates a [`TrayIcon`] with a four-item context menu ("Launch SimPro", "Launch SimHub",
/// "Launch SteamVR", and "Exit") and a white 16×16 pixel icon. The returned [`MenuId`] values
/// identify the menu items and must be matched against [`tray_icon::menu::MenuEvent`]s in the
/// event loop.
///
/// # Returns
///
/// A tuple of:
/// - The active [`TrayIcon`] — MUST be kept alive (bound to a variable) for the icon to
///   remain visible in the system tray.
/// - The [`MenuId`] for the "Launch SimPro" menu item.
/// - The [`MenuId`] for the "Launch SimHub" menu item.
/// - The [`MenuId`] for the "Launch SteamVR" menu item.
/// - The [`MenuId`] for the "Exit" menu item.
///
/// # Panics
///
/// Panics if the icon RGBA data is invalid or if the operating system refuses to create
/// the tray icon.
///
/// # Examples
///
/// ```no_run
/// let (_tray, launch_simpro_id, launch_simhub_id, launch_steamvr_id, exit_id) = autolauncher::tray::build();
/// ```
pub fn build() -> (TrayIcon, MenuId, MenuId, MenuId, MenuId) {
    let launch_simpro_item = MenuItem::new("Launch SimPro", true, None);
    let launch_simhub_item = MenuItem::new("Launch SimHub", true, None);
    let launch_steamvr_item = MenuItem::new("Launch SteamVR", true, None);
    let exit_item = MenuItem::new("Exit", true, None);

    let launch_simpro_id = launch_simpro_item.id().clone();
    let launch_simhub_id = launch_simhub_item.id().clone();
    let launch_steamvr_id = launch_steamvr_item.id().clone();
    let exit_id = exit_item.id().clone();

    let menu = Menu::new();
    menu.append(&launch_simpro_item)
        .expect("failed to append Launch SimPro item");
    menu.append(&launch_simhub_item)
        .expect("failed to append Launch SimHub item");
    menu.append(&launch_steamvr_item)
        .expect("failed to append Launch SteamVR item");
    menu.append(&exit_item).expect("failed to append Exit item");

    // 16×16 fully opaque white icon encoded as raw RGBA bytes.
    let icon_rgba: Vec<u8> = vec![255u8; 16 * 16 * 4];
    let icon = Icon::from_rgba(icon_rgba, 16, 16).expect("failed to create icon");

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("SimRig Auto Launcher")
        .with_icon(icon)
        .build()
        .expect("failed to build tray icon");

    (
        tray_icon,
        launch_simpro_id,
        launch_simhub_id,
        launch_steamvr_id,
        exit_id,
    )
}
