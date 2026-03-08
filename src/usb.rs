//! USB hotplug watching for SimRig Auto Launcher.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver};

use futures_lite::StreamExt;
use nusb::{DeviceId, MaybeFuture};

/// Spawns a background thread that watches for a USB device with the given vendor and product ID.
///
/// Devices already connected when this function is called are recorded and excluded from
/// notifications, ensuring the application does not trigger a launch for a device that was
/// plugged in before the application started.
///
/// # Arguments
///
/// * `vid` — The USB vendor ID to watch for (e.g. `0x0483`).
/// * `pid` — The USB product ID to watch for (e.g. `0x0522`).
/// * `label` — A short human-readable name used as a log prefix (e.g. `"simagic"`).
///
/// # Returns
///
/// A [`Receiver`] that yields `()` each time a new matching device connection is detected.
/// The receiver may be polled with [`try_recv`](Receiver::try_recv) on the main thread
/// without blocking.
///
/// # Panics
///
/// Does not panic. Errors opening the USB watch are logged and the background thread
/// exits cleanly.
///
/// # Examples
///
/// ```no_run
/// let rx = autolauncher::usb::start_watcher(0x0483, 0x0522, "simagic");
/// // Poll rx.try_recv() in the main event loop.
/// ```
/// Returns `true` if a USB device with the given vendor and product ID is currently connected.
///
/// Returns `false` on any OS error rather than panicking.
pub fn is_connected(vid: u16, pid: u16) -> bool {
    match nusb::list_devices().wait() {
        Ok(mut devices) => devices.any(|d| d.vendor_id() == vid && d.product_id() == pid),
        Err(_) => false,
    }
}

pub fn start_watcher(vid: u16, pid: u16, label: &'static str) -> Receiver<()> {
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        // Snapshot devices already connected at startup so we can exclude them.
        let known_at_start: HashSet<DeviceId> = match nusb::list_devices().wait() {
            Ok(devices) => {
                let ids: HashSet<DeviceId> = devices
                    .filter(|d: &nusb::DeviceInfo| d.vendor_id() == vid && d.product_id() == pid)
                    .map(|d: nusb::DeviceInfo| d.id())
                    .collect();
                if ids.is_empty() {
                    log::info!("[usb::{label}] device not connected at startup");
                } else {
                    log::info!(
                        "[usb::{label}] device already connected at startup — will not auto-launch"
                    );
                }
                ids
            }
            Err(e) => {
                log::error!("[usb::{label}] failed to list devices at startup: {e}");
                HashSet::new()
            }
        };

        let watch = match nusb::watch_devices() {
            Ok(w) => {
                log::info!("[usb::{label}] hotplug watch started");
                w
            }
            Err(e) => {
                log::error!("[usb::{label}] failed to start device watch: {e}");
                return;
            }
        };

        // Track all known matching device IDs (startup + newly connected) so we can
        // identify disconnects, which only carry a DeviceId with no VID/PID info.
        let mut tracked_ids = known_at_start;

        futures_lite::future::block_on(async {
            let mut watch = watch;
            while let Some(event) = watch.next().await {
                match event {
                    nusb::hotplug::HotplugEvent::Connected(info)
                        if info.vendor_id() == vid && info.product_id() == pid =>
                    {
                        tracked_ids.insert(info.id());
                        log::info!("[usb::{label}] device connected — signalling launcher");
                        // Ignore send errors — they only occur if the receiver has been
                        // dropped (i.e. the application is shutting down).
                        let _ = tx.send(());
                    }
                    nusb::hotplug::HotplugEvent::Disconnected(id) if tracked_ids.contains(&id) => {
                        tracked_ids.remove(&id);
                        log::info!("[usb::{label}] device disconnected");
                    }
                    _ => {}
                }
            }
        });
    });

    rx
}
