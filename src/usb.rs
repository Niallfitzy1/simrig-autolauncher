//! USB hotplug watching for SimRig Auto Launcher.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver};

use futures_lite::StreamExt;
use nusb::{DeviceId, MaybeFuture};

const SIMAGIC_ALPHA_BASE_VID: u16 = 0x0483;
const SIMAGIC_ALPHA_BASE_PID: u16 = 0x0522;

/// Spawns a background thread that watches for the Simagic Alpha Base USB device.
///
/// Devices already connected when this function is called are recorded and excluded
/// from notifications, ensuring the application does not launch SimPro for a device
/// that was plugged in before the application started.
///
/// # Returns
///
/// A [`Receiver`] that yields `()` each time a new Simagic Alpha Base connection
/// is detected. The receiver may be polled with [`try_recv`](Receiver::try_recv) on
/// the main thread without blocking.
///
/// # Panics
///
/// Does not panic. Errors opening the USB watch are logged and the background
/// thread exits cleanly.
pub fn start_watcher() -> Receiver<()> {
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        // Snapshot devices already connected at startup so we can exclude them.
        let known_at_start: HashSet<DeviceId> =
            match nusb::list_devices().wait() {
                Ok(devices) => {
                    let ids: HashSet<DeviceId> = devices
                        .filter(|d: &nusb::DeviceInfo| {
                            d.vendor_id() == SIMAGIC_ALPHA_BASE_VID
                                && d.product_id() == SIMAGIC_ALPHA_BASE_PID
                        })
                        .map(|d: nusb::DeviceInfo| d.id())
                        .collect();
                    if ids.is_empty() {
                        log::info!("[usb] Simagic Alpha Base not connected at startup");
                    } else {
                        log::info!("[usb] Simagic Alpha Base already connected at startup — will not auto-launch");
                    }
                    ids
                }
                Err(e) => {
                    log::error!("[usb] failed to list devices at startup: {e}");
                    HashSet::new()
                }
            };

        let watch = match nusb::watch_devices() {
            Ok(w) => {
                log::info!("[usb] hotplug watch started");
                w
            }
            Err(e) => {
                log::error!("[usb] failed to start device watch: {e}");
                return;
            }
        };

        // Track all known Simagic device IDs (startup + newly connected) so we can
        // identify disconnects, which only carry a DeviceId with no VID/PID info.
        let mut simagic_ids = known_at_start;

        futures_lite::future::block_on(async {
            let mut watch = watch;
            while let Some(event) = watch.next().await {
                match event {
                    nusb::hotplug::HotplugEvent::Connected(info)
                        if info.vendor_id() == SIMAGIC_ALPHA_BASE_VID
                            && info.product_id() == SIMAGIC_ALPHA_BASE_PID =>
                    {
                        simagic_ids.insert(info.id());
                        log::info!("[usb] Simagic Alpha Base connected — signalling launcher");
                        // Ignore send errors — they only occur if the receiver has been
                        // dropped (i.e. the application is shutting down).
                        let _ = tx.send(());
                    }
                    nusb::hotplug::HotplugEvent::Disconnected(id)
                        if simagic_ids.contains(&id) =>
                    {
                        simagic_ids.remove(&id);
                        log::info!("[usb] Simagic Alpha Base disconnected");
                    }
                    _ => {}
                }
            }
        });
    });

    rx
}
