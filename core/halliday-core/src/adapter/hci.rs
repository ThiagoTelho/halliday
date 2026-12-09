//! HCI packets as a USB adapter carries them: commands on the control endpoint, events on the
//! interrupt endpoint, ACL data on the bulk endpoints, none with the UART's type byte.
//! (Bluetooth Core Specification, Vol 4, Part E.)

/// Command opcodes (OGF << 10 | OCF).
pub mod op {
    pub const INQUIRY: u16 = 0x0401;
    pub const INQUIRY_CANCEL: u16 = 0x0402;
    pub const CREATE_CONNECTION: u16 = 0x0405;
    pub const DISCONNECT: u16 = 0x0406;
    pub const ACCEPT_CONNECTION_REQUEST: u16 = 0x0409;
    pub const REJECT_CONNECTION_REQUEST: u16 = 0x040A;
    pub const LINK_KEY_REQUEST_REPLY: u16 = 0x040B;
    pub const LINK_KEY_REQUEST_NEGATIVE_REPLY: u16 = 0x040C;
    pub const PIN_CODE_REQUEST_NEGATIVE_REPLY: u16 = 0x040E;
    pub const AUTHENTICATION_REQUESTED: u16 = 0x0411;
    pub const SET_CONNECTION_ENCRYPTION: u16 = 0x0413;
    pub const REMOTE_NAME_REQUEST: u16 = 0x0419;
    pub const IO_CAPABILITY_REQUEST_REPLY: u16 = 0x042B;
    pub const USER_CONFIRMATION_REQUEST_REPLY: u16 = 0x042C;
    pub const QOS_SETUP: u16 = 0x0807;
    pub const SWITCH_ROLE: u16 = 0x080B;
    pub const WRITE_LINK_POLICY_SETTINGS: u16 = 0x080D;
    pub const WRITE_DEFAULT_LINK_POLICY_SETTINGS: u16 = 0x080F;
    pub const SET_EVENT_MASK: u16 = 0x0C01;
    pub const RESET: u16 = 0x0C03;
    pub const WRITE_LOCAL_NAME: u16 = 0x0C13;
    pub const WRITE_SCAN_ENABLE: u16 = 0x0C1A;
    pub const WRITE_CLASS_OF_DEVICE: u16 = 0x0C24;
    pub const WRITE_INQUIRY_MODE: u16 = 0x0C45;
    pub const WRITE_SIMPLE_PAIRING_MODE: u16 = 0x0C56;
    pub const READ_LOCAL_VERSION: u16 = 0x1001;
    pub const READ_BUFFER_SIZE: u16 = 0x1005;
    pub const READ_BD_ADDR: u16 = 0x1009;
    /// Realtek's own: the ROM's version, and one piece of the firmware.
    pub const RTK_READ_ROM_VERSION: u16 = 0xFC6D;
    pub const RTK_DOWNLOAD: u16 = 0xFC20;
}

/// Event codes.
pub mod ev {
    pub const INQUIRY_COMPLETE: u8 = 0x01;
    pub const CONNECTION_COMPLETE: u8 = 0x03;
    pub const CONNECTION_REQUEST: u8 = 0x04;
    pub const DISCONNECTION_COMPLETE: u8 = 0x05;
    pub const AUTHENTICATION_COMPLETE: u8 = 0x06;
    pub const REMOTE_NAME_REQUEST_COMPLETE: u8 = 0x07;
    pub const ENCRYPTION_CHANGE: u8 = 0x08;
    pub const QOS_SETUP_COMPLETE: u8 = 0x0D;
    pub const COMMAND_COMPLETE: u8 = 0x0E;
    pub const COMMAND_STATUS: u8 = 0x0F;
    pub const ROLE_CHANGE: u8 = 0x12;
    pub const NUMBER_OF_COMPLETED_PACKETS: u8 = 0x13;
    pub const PIN_CODE_REQUEST: u8 = 0x16;
    pub const LINK_KEY_REQUEST: u8 = 0x17;
    pub const LINK_KEY_NOTIFICATION: u8 = 0x18;
    pub const INQUIRY_RESULT_WITH_RSSI: u8 = 0x22;
    pub const EXTENDED_INQUIRY_RESULT: u8 = 0x2F;
    pub const IO_CAPABILITY_REQUEST: u8 = 0x31;
    pub const USER_CONFIRMATION_REQUEST: u8 = 0x33;
    pub const SIMPLE_PAIRING_COMPLETE: u8 = 0x36;
}

/// A device's address, as HCI carries it (least significant byte first).
pub type Address = [u8; 6];

/// The address as people write it, most significant byte first.
pub fn address_text(a: &Address) -> String {
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        a[5], a[4], a[3], a[2], a[1], a[0]
    )
}

/// The address from that text.
pub fn parse_address(text: &str) -> Option<Address> {
    let mut a = [0u8; 6];
    let mut parts = text.split(':');
    for i in (0..6).rev() {
        a[i] = u8::from_str_radix(parts.next()?, 16).ok()?;
    }
    parts.next().is_none().then_some(a)
}

/// A command packet: opcode, the parameters' length, the parameters.
pub fn command(opcode: u16, params: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(3 + params.len());
    p.extend_from_slice(&opcode.to_le_bytes());
    p.push(params.len() as u8);
    p.extend_from_slice(params);
    p
}

/// The opcode of a command packet.
pub fn command_opcode(packet: &[u8]) -> u16 {
    u16::from_le_bytes([packet[0], packet[1]])
}

/// An event: its code and parameters. None when the bytes are not one whole event.
pub fn event(packet: &[u8]) -> Option<(u8, &[u8])> {
    let len = *packet.get(1)? as usize;
    (packet.len() == 2 + len).then(|| (packet[0], &packet[2..]))
}

/// The length a whole event will have, from its first two bytes.
pub fn event_len(start: &[u8]) -> Option<usize> {
    Some(2 + *start.get(1)? as usize)
}

/// An ACL packet for a connection: `first` says it starts an L2CAP frame.
pub fn acl(handle: u16, first: bool, data: &[u8]) -> Vec<u8> {
    // Packet boundary 0b10: the first piece of a frame the adapter may flush; 0b01: more of it.
    let flags: u16 = if first { 0b10 } else { 0b01 };
    let mut p = Vec::with_capacity(4 + data.len());
    p.extend_from_slice(&((handle & 0x0FFF) | (flags << 12)).to_le_bytes());
    p.extend_from_slice(&(data.len() as u16).to_le_bytes());
    p.extend_from_slice(data);
    p
}

/// An ACL packet taken apart: the connection, whether it starts a frame, its data.
pub fn parse_acl(packet: &[u8]) -> Option<(u16, bool, &[u8])> {
    if packet.len() < 4 {
        return None;
    }
    let head = u16::from_le_bytes([packet[0], packet[1]]);
    let len = u16::from_le_bytes([packet[2], packet[3]]) as usize;
    if packet.len() != 4 + len {
        return None;
    }
    let boundary = (head >> 12) & 0b11;
    Some((head & 0x0FFF, boundary != 0b01, &packet[4..]))
}

/// The length a whole ACL packet will have, from its first four bytes.
pub fn acl_len(start: &[u8]) -> Option<usize> {
    (start.len() >= 4).then(|| 4 + u16::from_le_bytes([start[2], start[3]]) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_reads_as_people_write_it_and_back() {
        let a: Address = [0x66, 0x55, 0x44, 0x33, 0x22, 0x11];
        assert_eq!(address_text(&a), "11:22:33:44:55:66");
        assert_eq!(parse_address("11:22:33:44:55:66"), Some(a));
        assert_eq!(parse_address("11:22:33:44:55"), None);
        assert_eq!(parse_address("11:22:33:44:55:66:00"), None);
    }

    #[test]
    fn a_command_carries_its_opcode_and_length() {
        assert_eq!(command(op::RESET, &[]), [0x03, 0x0C, 0x00]);
        let c = command(op::WRITE_SCAN_ENABLE, &[2]);
        assert_eq!(c, [0x1A, 0x0C, 0x01, 0x02]);
        assert_eq!(command_opcode(&c), op::WRITE_SCAN_ENABLE);
    }

    #[test]
    fn an_event_is_whole_or_nothing() {
        assert_eq!(
            event(&[0x0E, 0x04, 0x01, 0x03, 0x0C, 0x00]),
            Some((0x0E, &[0x01, 0x03, 0x0C, 0x00][..]))
        );
        assert_eq!(event(&[0x0E, 0x04, 0x01]), None);
        assert_eq!(event_len(&[0x0E, 0x04]), Some(6));
    }

    #[test]
    fn acl_packets_say_which_connection_and_whether_a_frame_starts() {
        let p = acl(0x00C, true, &[1, 2, 3]);
        assert_eq!(p, [0x0C, 0x20, 0x03, 0x00, 1, 2, 3]);
        assert_eq!(parse_acl(&p), Some((0x00C, true, &[1, 2, 3][..])));
        let more = acl(0x00C, false, &[4]);
        assert_eq!(parse_acl(&more), Some((0x00C, false, &[4][..])));
        assert_eq!(acl_len(&p[..4]), Some(7));
        assert_eq!(parse_acl(&p[..5]), None);
    }
}
