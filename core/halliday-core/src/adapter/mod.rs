//! A USB Bluetooth adapter of Halliday's own for the Sense controllers (an optional accessory).
//!
//! macOS holds two controllers at a report every 15 ms and no call from an app changes that.
//! An adapter macOS leaves alone, driven here, gives about 400 reports a second from each of
//! two controllers. This is the Bluetooth host for it, only as much of one as a Sense
//! controller needs: Bluetooth Classic, one ACL link per controller with the adapter leading
//! it, Secure Simple Pairing without a PIN, and the two L2CAP channels of the HID profile.
//!
//! Written from the Bluetooth Core Specification (HCI, L2CAP) and the HID profile, with
//! Google's Bumble (Apache-2.0) as the reference for the order of operations and for
//! Realtek's firmware download; see THIRD-PARTY.md. No code of the Linux kernel's.
//!
//! - `hci`: packets to and from the adapter, pure.
//! - `realtek`: the firmware file an RTL8761B needs at every start, pure.
//! - `host`: the state machine (`Host`), pure: adapter packets and the clock in, packets and
//!   `Note`s out. Tested by feeding it an adapter's side of the conversation.
//! - `usb` (feature `usb`): the adapter on USB, and the threads that run a `Host` on it.

pub mod hci;
pub mod host;
pub mod realtek;
#[cfg(feature = "usb")]
pub mod usb;
