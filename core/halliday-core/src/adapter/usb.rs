//! The adapter on USB, and the threads that run a `Host` on it: one reads its events, one its
//! data, one keeps time. A Bluetooth adapter's USB interface (Bluetooth Core Specification,
//! Vol 4, Part B): commands as a class request on the control endpoint, events on an
//! interrupt endpoint, ACL data on a pair of bulk endpoints, all on interface 0.

use super::hci;
use super::host::{Hand, Host, Keys, Note};
use crate::time::host_time_ns;
use rusb::{Context, DeviceHandle, Direction, TransferType, UsbContext};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// The adapters Halliday drives, by USB vendor and product: Realtek RTL8761B ones.
pub const KNOWN: &[(u16, u16)] = &[
    (0x2357, 0x0604), // TP-Link UB500
    (0x0BDA, 0x8771), // Realtek's own id, under many names
    (0x0BDA, 0xA725),
    (0x0BDA, 0xA728),
];

/// What a note is given to: the note and the host time it came with (a report's arrival).
pub type Sink = Box<dyn FnMut(Note, i64) + Send>;

struct Shared {
    host: Mutex<Host>,
    device: DeviceHandle<Context>,
    events_in: u8,
    data_in: u8,
    data_out: u8,
    /// Held while packets go to the adapter, so they go in the host's order.
    sending: Mutex<()>,
    sink: Mutex<Sink>,
    keys_path: Option<PathBuf>,
    stop: AtomicBool,
}

/// An adapter being driven. Dropping it ends the controllers' links and lets the adapter go.
pub struct Adapter {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

/// Whether a known adapter is plugged in.
pub fn present() -> bool {
    find().is_some()
}

/// What is plugged in, as far as the controllers' adapter goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// No USB Bluetooth adapter at all.
    Nothing,
    /// One Halliday drives (`KNOWN`), by its USB vendor and product.
    Known(u16, u16),
    /// A USB Bluetooth adapter Halliday has no support for.
    Other(u16, u16),
}

/// USB's class, subclass and protocol of a Bluetooth adapter (a wireless controller, radio
/// frequency, Bluetooth programming interface), on the device itself or on an interface.
const BLUETOOTH_CLASS: (u8, u8, u8) = (0xE0, 0x01, 0x01);

/// What one USB device is: `classes` are its own class triple and its interfaces'.
pub fn kind(vendor: u16, product: u16, classes: &[(u8, u8, u8)]) -> Seen {
    if KNOWN.contains(&(vendor, product)) {
        Seen::Known(vendor, product)
    } else if classes.contains(&BLUETOOTH_CLASS) {
        Seen::Other(vendor, product)
    } else {
        Seen::Nothing
    }
}

/// Of several devices, a known adapter is the answer, else another Bluetooth adapter.
pub fn best(seen: impl IntoIterator<Item = Seen>) -> Seen {
    let mut answer = Seen::Nothing;
    for one in seen {
        match (one, answer) {
            (Seen::Known(..), _) => return one,
            (Seen::Other(..), Seen::Nothing) => answer = one,
            _ => {}
        }
    }
    answer
}

/// Looks at what is plugged in: descriptors only, nothing is opened or claimed.
pub fn look() -> Seen {
    let Ok(ctx) = crate::psvr2::usb::context() else {
        return Seen::Nothing;
    };
    let Ok(devices) = ctx.devices() else {
        return Seen::Nothing;
    };
    best(devices.iter().filter_map(|d| {
        let desc = d.device_descriptor().ok()?;
        let mut classes = vec![(
            desc.class_code(),
            desc.sub_class_code(),
            desc.protocol_code(),
        )];
        if let Ok(config) = d.config_descriptor(0) {
            for setting in config.interfaces().flat_map(|i| i.descriptors()) {
                classes.push((
                    setting.class_code(),
                    setting.sub_class_code(),
                    setting.protocol_code(),
                ));
            }
        }
        Some(kind(desc.vendor_id(), desc.product_id(), &classes))
    }))
}

fn find() -> Option<rusb::Device<Context>> {
    let ctx = crate::psvr2::usb::context().ok()?;
    ctx.devices().ok()?.iter().find(|d| {
        d.device_descriptor()
            .is_ok_and(|desc| KNOWN.contains(&(desc.vendor_id(), desc.product_id())))
    })
}

impl Adapter {
    /// Opens the adapter and starts it. `keys_path`: where the paired controllers are kept
    /// (read now, written at every change). `firmware`, `config`: Realtek's files, for an
    /// adapter that turns out to need them. Everything that happens after comes as notes.
    pub fn open(
        keys_path: Option<PathBuf>,
        firmware: Option<Vec<u8>>,
        config: Option<Vec<u8>>,
        sink: Sink,
    ) -> Result<Adapter, String> {
        let device = find().ok_or("no adapter is plugged in")?;
        // Freshly plugged in, an adapter no driver of macOS's takes has no configuration chosen
        // yet (seen on the real one: "Entity not found" asking for the active one): its first
        // is read, and chosen below once the adapter is open.
        let descriptor = device
            .config_descriptor(0)
            .map_err(|e| format!("the adapter's description: {e}"))?;
        let (mut events_in, mut data_in, mut data_out) = (0, 0, 0);
        for interface in descriptor.interfaces().filter(|i| i.number() == 0) {
            for setting in interface.descriptors().filter(|s| s.setting_number() == 0) {
                for e in setting.endpoint_descriptors() {
                    match (e.transfer_type(), e.direction()) {
                        (TransferType::Interrupt, Direction::In) => events_in = e.address(),
                        (TransferType::Bulk, Direction::In) => data_in = e.address(),
                        (TransferType::Bulk, Direction::Out) => data_out = e.address(),
                        _ => {}
                    }
                }
            }
        }
        if events_in == 0 || data_in == 0 || data_out == 0 {
            return Err("the adapter does not look like a Bluetooth adapter".into());
        }
        let handle = device
            .open()
            .map_err(|e| format!("opening the adapter: {e}"))?;
        if let Some(number) =
            configuration_to_choose(handle.active_configuration().ok(), descriptor.number())
        {
            handle
                .set_active_configuration(number)
                .map_err(|e| format!("configuring the adapter: {e}"))?;
        }
        handle
            .claim_interface(0)
            .map_err(|e| format!("taking the adapter: {e}"))?;
        let keys = keys_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| Keys::from_text(&t))
            .unwrap_or_default();
        let mut host = Host::new(keys, firmware, config);
        // `HALLIDAY_ADAPTER_QOS=0`: the links left at the adapter's own poll interval, to
        // compare the holes in the reports with and without.
        host.quick_poll = std::env::var("HALLIDAY_ADAPTER_QOS").map_or(true, |v| v != "0");
        let shared = Arc::new(Shared {
            host: Mutex::new(host),
            device: handle,
            events_in,
            data_in,
            data_out,
            sending: Mutex::new(()),
            sink: Mutex::new(sink),
            keys_path,
            stop: AtomicBool::new(false),
        });
        let mut threads = Vec::new();
        for (name, which) in [("events", 0u8), ("data", 1), ("clock", 2)] {
            let shared = shared.clone();
            let thread = std::thread::Builder::new()
                .name(format!("halliday.adapter.{name}"))
                .spawn(move || match which {
                    0 => shared.read(false),
                    1 => shared.read(true),
                    _ => shared.clock(),
                })
                .map_err(|e| format!("starting the adapter's threads: {e}"))?;
            threads.push(thread);
        }
        shared.drain();
        Ok(Adapter { shared, threads })
    }

    fn with<T>(&self, f: impl FnOnce(&mut Host) -> T) -> T {
        let out = {
            let mut host = self.shared.host.lock().unwrap_or_else(|e| e.into_inner());
            host.tick(host_time_ns());
            f(&mut host)
        };
        self.shared.drain();
        out
    }

    pub fn send_output(&self, hand: Hand, report: &[u8]) -> bool {
        self.with(|h| h.send_output(hand, report))
    }

    pub fn get_feature(&self, hand: Hand, id: u8, size: u16) -> bool {
        self.with(|h| h.get_feature(hand, id, size))
    }

    pub fn set_feature(&self, hand: Hand, report: &[u8]) -> bool {
        self.with(|h| h.set_feature(hand, report))
    }

    pub fn set_pairing(&self, on: bool) {
        self.with(|h| h.set_pairing(on));
    }

    pub fn forget(&self, address: &hci::Address) {
        self.with(|h| h.forget(address));
    }

    /// The paired controllers: address and name.
    pub fn paired(&self) -> Vec<(hci::Address, String)> {
        let host = self.shared.host.lock().unwrap_or_else(|e| e.into_inner());
        host.keys()
            .0
            .iter()
            .map(|k| (k.address, k.name.clone()))
            .collect()
    }

    pub fn connected(&self) -> Vec<Hand> {
        self.shared
            .host
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .connected()
    }

    /// False once the adapter failed or was unplugged.
    pub fn alive(&self) -> bool {
        !self.shared.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Adapter {
    fn drop(&mut self) {
        // The controllers are told the link is over, so they switch off instead of searching.
        self.with(Host::disconnect_all);
        std::thread::sleep(Duration::from_millis(150));
        self.shared.stop.store(true, Ordering::Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
        let _ = self.shared.device.release_interface(0);
    }
}

/// `HALLIDAY_ADAPTER_TRACE=1`: the commands sent and the events' first bytes, on stderr.
/// (Never a whole event: one may hold an address or a key.)
fn trace() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("HALLIDAY_ADAPTER_TRACE").is_some())
}

impl Shared {
    /// Sends what the host has for the adapter and hands its notes on.
    fn drain(&self) {
        {
            let _order = self.sending.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                let next = self
                    .host
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .next_packet();
                let Some((is_command, packet)) = next else {
                    break;
                };
                let timeout = Duration::from_millis(500);
                if trace() && is_command {
                    eprintln!(
                        "[adapter] command {:#06x}, {} bytes",
                        hci::command_opcode(&packet),
                        packet.len()
                    );
                }
                let sent = if is_command {
                    // Host to device, class request, to the device: an HCI command.
                    self.device
                        .write_control(0x20, 0, 0, 0, &packet, timeout)
                        .map(|_| ())
                } else {
                    self.device
                        .write_bulk(self.data_out, &packet, timeout)
                        .map(|_| ())
                };
                if let Err(e) = sent {
                    self.fail(format!("writing to the adapter: {e}"));
                    return;
                }
            }
        }
        loop {
            let note = self
                .host
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .next_note();
            let Some(note) = note else { break };
            self.give(note);
        }
    }

    fn give(&self, note: Note) {
        if note == Note::KeysChanged {
            if let Some(path) = &self.keys_path {
                let text = self
                    .host
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .keys()
                    .to_text();
                if let Some(folder) = path.parent() {
                    let _ = std::fs::create_dir_all(folder);
                }
                let _ = std::fs::write(path, text);
                // The keys let a device pass for this adapter to the controllers: the user's alone.
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
                }
            }
        }
        if matches!(note, Note::Failed(_)) {
            self.stop.store(true, Ordering::Relaxed);
        }
        let mut sink = self.sink.lock().unwrap_or_else(|e| e.into_inner());
        (sink)(note, host_time_ns());
    }

    fn fail(&self, why: String) {
        if !self.stop.swap(true, Ordering::Relaxed) {
            self.give(Note::Failed(why));
        }
    }

    /// Reads events (the interrupt endpoint) or data (the bulk one) until told to stop. A
    /// packet may come in several transfers: its own length says when it is whole.
    fn read(&self, data: bool) {
        crate::time::make_thread_interactive();
        let mut pending: Vec<u8> = Vec::new();
        let mut buffer = [0u8; 2048];
        while !self.stop.load(Ordering::Relaxed) {
            let n = match self.read_some(data, &mut buffer) {
                Ok(0) => continue,
                Ok(n) => n,
                Err(code) => {
                    self.fail(format!("the adapter is gone (USB error {code})"));
                    return;
                }
            };
            // A packet's first bytes say what it is: nothing whole starts with a zero (no such
            // event; no link has handle 0 with no flags). Bytes that do are not a packet's start.
            if pending.is_empty() && buffer[0] == 0 && (!data || buffer[1] == 0) {
                continue;
            }
            let now = host_time_ns();
            if trace() && !data {
                eprintln!(
                    "[adapter] event, {n} bytes read: {:02x?}",
                    &buffer[..n.min(3)]
                );
            }
            pending.extend_from_slice(&buffer[..n]);
            loop {
                let whole = if data {
                    hci::acl_len(&pending)
                } else {
                    hci::event_len(&pending)
                };
                let Some(len) = whole.filter(|&len| pending.len() >= len) else {
                    break;
                };
                {
                    let mut host = self.host.lock().unwrap_or_else(|e| e.into_inner());
                    if data {
                        host.acl(&pending[..len], now);
                    } else {
                        host.event(&pending[..len], now);
                    }
                }
                pending.drain(..len);
                self.drain();
            }
        }
    }

    /// Reads from the events' or the data's endpoint for up to 200 ms. What arrived before the
    /// time ran out is kept: a long event comes in many small USB packets, and rusb's own
    /// reads throw the part already received away when the time ends in the middle of one
    /// (seen on the real adapter: half an inquiry answer lost, then every event misread).
    fn read_some(&self, data: bool, buffer: &mut [u8]) -> Result<usize, i32> {
        use rusb::ffi::{constants, libusb_bulk_transfer, libusb_interrupt_transfer};
        let mut transferred: std::os::raw::c_int = 0;
        let length = buffer.len() as std::os::raw::c_int;
        // SAFETY: the handle is open for as long as `self` lives, and the buffer is ours for
        // the call, which writes at most `length` bytes into it.
        let code = unsafe {
            if data {
                libusb_bulk_transfer(
                    self.device.as_raw(),
                    self.data_in,
                    buffer.as_mut_ptr(),
                    length,
                    &mut transferred,
                    200,
                )
            } else {
                libusb_interrupt_transfer(
                    self.device.as_raw(),
                    self.events_in,
                    buffer.as_mut_ptr(),
                    length,
                    &mut transferred,
                    200,
                )
            }
        };
        if code == 0
            || code == constants::LIBUSB_ERROR_TIMEOUT
            || (code == constants::LIBUSB_ERROR_INTERRUPTED && transferred > 0)
        {
            Ok(transferred.max(0) as usize)
        } else {
            Err(code)
        }
    }

    fn clock(&self) {
        while !self.stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(50));
            self.host
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .tick(host_time_ns());
            self.drain();
        }
    }
}

/// The USB configuration to choose before taking the adapter's interface, if any. `active`:
/// what the adapter says is chosen now (none when it can't say: freshly plugged in, with no
/// driver of macOS's, nothing is chosen and the question fails); `first`: the number of its
/// first configuration. Choosing again the one already chosen would reset the adapter.
fn configuration_to_choose(active: Option<u8>, first: u8) -> Option<u8> {
    (active != Some(first)).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A freshly plugged adapter could not be taken until it had been unplugged and plugged
    // in again with Halliday running, or another program had configured it (2026-12-08).
    #[test]
    fn a_freshly_plugged_adapter_gets_its_first_configuration_and_a_configured_one_is_left() {
        // Nothing chosen: the question itself fails, or the adapter says 0.
        assert_eq!(configuration_to_choose(None, 1), Some(1));
        assert_eq!(configuration_to_choose(Some(0), 1), Some(1));
        // Already on its first: left alone.
        assert_eq!(configuration_to_choose(Some(1), 1), None);
        // On another one: put on the first, whose endpoints the host reads.
        assert_eq!(configuration_to_choose(Some(2), 1), Some(1));
    }

    #[test]
    fn an_adapter_is_told_from_any_other_bluetooth_adapter_and_from_no_adapter() {
        // The recommended adapter, whatever classes it shows.
        assert_eq!(kind(0x2357, 0x0604, &[]), Seen::Known(0x2357, 0x0604));
        // Another maker's Bluetooth adapter: by its class on the device, or on an interface
        // of a device that names none itself.
        let other = Seen::Other(0x0A12, 0x0001);
        assert_eq!(kind(0x0A12, 0x0001, &[(0xE0, 0x01, 0x01)]), other);
        assert_eq!(kind(0x0A12, 0x0001, &[(0xEF, 2, 1), (0xE0, 1, 1)]), other);
        // A keyboard, a hub, a Wi-Fi radio (same class, another protocol): not adapters.
        assert_eq!(kind(0x05AC, 0x0250, &[(0, 0, 0), (3, 1, 1)]), Seen::Nothing);
        assert_eq!(kind(0x0BDA, 0x8812, &[(0xE0, 0x01, 0x03)]), Seen::Nothing);
        // With both plugged in, the one Halliday drives is the answer, in any order.
        let known = Seen::Known(0x0BDA, 0x8771);
        assert_eq!(best([other, known]), known);
        assert_eq!(best([known, other]), known);
        assert_eq!(best([Seen::Nothing, other, Seen::Nothing]), other);
        assert_eq!(best([]), Seen::Nothing);
    }
}
