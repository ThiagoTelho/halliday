//! The host against a stand-in adapter that answers as a real one does.

use super::*;

const LEFT: Address = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66];
const RIGHT: Address = [0x21, 0x22, 0x33, 0x44, 0x55, 0x66];
const LEFT_NAME: &str = "PlayStation VR2 Sense Controller (L)";
const RIGHT_NAME: &str = "PlayStation VR2 Sense Controller (R)";
const MS: i64 = 1_000_000;

fn complete(opcode: u16, ret: &[u8]) -> Vec<u8> {
    let mut e = vec![ev::COMMAND_COMPLETE, 3 + ret.len() as u8, 1];
    e.extend_from_slice(&opcode.to_le_bytes());
    e.extend_from_slice(ret);
    e
}

fn status(opcode: u16, status: u8) -> Vec<u8> {
    let mut e = vec![ev::COMMAND_STATUS, 4, status, 1];
    e.extend_from_slice(&opcode.to_le_bytes());
    e
}

fn event(code: u8, params: &[u8]) -> Vec<u8> {
    let mut e = vec![code, params.len() as u8];
    e.extend_from_slice(params);
    e
}

/// An L2CAP frame from a controller, in one ACL packet.
fn frame(handle: u16, cid: u16, body: &[u8]) -> Vec<u8> {
    let mut f = (body.len() as u16).to_le_bytes().to_vec();
    f.extend_from_slice(&cid.to_le_bytes());
    f.extend_from_slice(body);
    hci::acl(handle, true, &f)
}

fn signal(code: u8, id: u8, data: &[u8]) -> Vec<u8> {
    let mut c = vec![code, id];
    c.extend_from_slice(&(data.len() as u16).to_le_bytes());
    c.extend_from_slice(data);
    c
}

fn key(address: Address, name: &str) -> Key {
    Key {
        address,
        key: [7; 16],
        kind: 4,
        name: name.to_string(),
    }
}

/// The host and an adapter that answers every command at once.
struct Rig {
    host: Host,
    now: i64,
    /// The adapter is an RTL8761B on its ROM until its firmware is loaded.
    rom: bool,
    downloaded: usize,
    /// A status to refuse the next command of this opcode with.
    refuse: Option<(u16, u8)>,
    /// The adapter keeps the data packets it is given, reporting none as sent.
    hold: bool,
    commands: Vec<(u16, Vec<u8>)>,
    data: Vec<Vec<u8>>,
    notes: Vec<Note>,
}

impl Rig {
    fn new(keys: Keys, rom: bool, firmware: Option<Vec<u8>>) -> Rig {
        let mut rig = Rig {
            host: Host::new(keys, firmware, None),
            now: 0,
            rom,
            downloaded: 0,
            refuse: None,
            hold: false,
            commands: Vec::new(),
            data: Vec::new(),
            notes: Vec::new(),
        };
        rig.pump();
        rig
    }

    /// An adapter up, with these controllers already paired.
    fn up(keys: Vec<Key>) -> Rig {
        let mut rig = Rig::new(Keys(keys), false, None);
        assert!(rig.host.is_up());
        rig.clear();
        rig
    }

    fn clear(&mut self) {
        self.commands.clear();
        self.data.clear();
        self.notes.clear();
    }

    /// Sends what the host has to send and answers it, until it has nothing more.
    fn pump(&mut self) {
        loop {
            while let Some((is_command, packet)) = self.host.next_packet() {
                if !is_command {
                    if !self.hold {
                        // Sent over the air at once: the adapter has room for it again.
                        let done = [1, packet[0], packet[1] & 0x0F, 1, 0];
                        self.host
                            .event(&event(ev::NUMBER_OF_COMPLETED_PACKETS, &done), self.now);
                    }
                    self.data.push(packet);
                    continue;
                }
                let opcode = hci::command_opcode(&packet);
                self.commands.push((opcode, packet[3..].to_vec()));
                let answer = self.answer(opcode);
                self.host.event(&answer, self.now);
            }
            let mut any = false;
            while let Some(note) = self.host.next_note() {
                // Log lines are for people: the tests look at what the host does.
                if !matches!(note, Note::Log(_)) {
                    self.notes.push(note);
                }
                any = true;
            }
            if !any && self.host.commands.is_empty() {
                break;
            }
        }
    }

    fn answer(&mut self, opcode: u16) -> Vec<u8> {
        if let Some((refused, why)) = self.refuse {
            if refused == opcode {
                self.refuse = None;
                return status(opcode, why);
            }
        }
        match opcode {
            op::READ_LOCAL_VERSION if self.rom => {
                complete(opcode, &[0, 0x0A, 0x0B, 0x00, 0x0A, 0x5D, 0x00, 0x61, 0x87])
            }
            op::READ_LOCAL_VERSION => {
                complete(opcode, &[0, 0x0A, 0xC6, 0xDF, 0x0A, 0x5D, 0x00, 0x22, 0xD9])
            }
            op::RTK_READ_ROM_VERSION => complete(opcode, &[0, 1]),
            op::RTK_DOWNLOAD => {
                self.downloaded += 1;
                if self.commands.last().is_some_and(|c| c.1[0] & 0x80 != 0) {
                    self.rom = false;
                }
                complete(opcode, &[0, 0])
            }
            op::READ_BD_ADDR => complete(opcode, &[0, 1, 2, 3, 4, 5, 6]),
            op::READ_BUFFER_SIZE => {
                complete(opcode, &[0, 0xFD, 0x03, 0xFF, 0x08, 0x00, 0x0C, 0x00])
            }
            op::INQUIRY
            | op::CREATE_CONNECTION
            | op::ACCEPT_CONNECTION_REQUEST
            | op::REJECT_CONNECTION_REQUEST
            | op::AUTHENTICATION_REQUESTED
            | op::SET_CONNECTION_ENCRYPTION
            | op::REMOTE_NAME_REQUEST
            | op::SWITCH_ROLE
            | op::QOS_SETUP
            | op::DISCONNECT => status(opcode, 0),
            _ => complete(opcode, &[0]),
        }
    }

    fn event(&mut self, code: u8, params: &[u8]) {
        self.host.event(&event(code, params), self.now);
        self.pump();
    }

    fn acl(&mut self, packet: &[u8]) {
        self.host.acl(packet, self.now);
        self.pump();
    }

    fn wait(&mut self, ns: i64) {
        self.now += ns;
        self.host.tick(self.now);
        self.pump();
    }

    fn sent(&self, opcode: u16) -> Vec<&Vec<u8>> {
        self.commands
            .iter()
            .filter(|c| c.0 == opcode)
            .map(|c| &c.1)
            .collect()
    }

    /// The signaling commands the host sent on a link: (code, id, data).
    fn signals(&self) -> Vec<(u8, u8, Vec<u8>)> {
        let mut out = Vec::new();
        for d in &self.data {
            let (_, _, body) = hci::parse_acl(d).unwrap();
            if u16::from_le_bytes([body[2], body[3]]) == CID_SIGNALING {
                out.push((body[4], body[5], body[8..].to_vec()));
            }
        }
        out
    }

    /// A paired controller presses PS: it connects, proves its key and encrypts by itself.
    fn connects(&mut self, address: Address, handle: u16, leads: bool) {
        let mut request = address.to_vec();
        request.extend_from_slice(&[0x08, 0x25, 0x00, 0x01]);
        self.event(ev::CONNECTION_REQUEST, &request);
        if leads {
            let mut role = vec![0];
            role.extend_from_slice(&address);
            role.push(0x00);
            self.event(ev::ROLE_CHANGE, &role);
        }
        let mut done = vec![0];
        done.extend_from_slice(&handle.to_le_bytes());
        done.extend_from_slice(&address);
        done.extend_from_slice(&[0x01, 0x00]);
        self.event(ev::CONNECTION_COMPLETE, &done);
        self.event(ev::LINK_KEY_REQUEST, &address);
        let mut on = vec![0];
        on.extend_from_slice(&handle.to_le_bytes());
        on.push(1);
        self.event(ev::ENCRYPTION_CHANGE, &on);
    }

    /// The controller opens one of its channels and both sides configure it.
    fn controller_opens(&mut self, handle: u16, psm: u16, its_cid: u16) {
        let before = self.signals().len();
        let mut d = psm.to_le_bytes().to_vec();
        d.extend_from_slice(&its_cid.to_le_bytes());
        self.acl(&frame(handle, CID_SIGNALING, &signal(0x02, 9, &d)));
        let sent = self.signals()[before..].to_vec();
        // Our answer (success, our id for the channel) and our configuration request.
        assert_eq!(sent[0].0, 0x03);
        assert_eq!(&sent[0].2[4..6], &[0, 0]);
        let ours = u16::from_le_bytes([sent[0].2[0], sent[0].2[1]]);
        assert_eq!(sent[1].0, 0x04);
        assert_eq!(&sent[1].2[0..2], &its_cid.to_le_bytes());
        // Its configuration request, and its answer to ours.
        let mut request = ours.to_le_bytes().to_vec();
        request.extend_from_slice(&[0, 0, 0x01, 0x02, 0x30, 0x00]);
        self.acl(&frame(handle, CID_SIGNALING, &signal(0x04, 10, &request)));
        let mut answer = ours.to_le_bytes().to_vec();
        answer.extend_from_slice(&[0, 0, 0, 0]);
        self.acl(&frame(
            handle,
            CID_SIGNALING,
            &signal(0x05, sent[1].1, &answer),
        ));
    }

    /// The controller answers a channel the host asked for, and both sides configure it.
    fn host_opens(&mut self, handle: u16, psm: u16, its_cid: u16) {
        let asked = self
            .signals()
            .into_iter()
            .rfind(|s| s.0 == 0x02)
            .expect("a connection request");
        assert_eq!(&asked.2[0..2], &psm.to_le_bytes());
        let ours = u16::from_le_bytes([asked.2[2], asked.2[3]]);
        let before = self.signals().len();
        let mut answer = its_cid.to_le_bytes().to_vec();
        answer.extend_from_slice(&ours.to_le_bytes());
        answer.extend_from_slice(&[0, 0, 0, 0]);
        self.acl(&frame(
            handle,
            CID_SIGNALING,
            &signal(0x03, asked.1, &answer),
        ));
        let configure = self.signals()[before..]
            .iter()
            .find(|s| s.0 == 0x04)
            .cloned()
            .expect("a configuration request");
        let mut ok = ours.to_le_bytes().to_vec();
        ok.extend_from_slice(&[0, 0, 0, 0]);
        self.acl(&frame(
            handle,
            CID_SIGNALING,
            &signal(0x05, configure.1, &ok),
        ));
        let mut request = ours.to_le_bytes().to_vec();
        request.extend_from_slice(&[0, 0]);
        self.acl(&frame(handle, CID_SIGNALING, &signal(0x04, 11, &request)));
    }

    /// A paired controller, connected with both channels open.
    fn ready(&mut self, address: Address, handle: u16) {
        self.connects(address, handle, true);
        self.controller_opens(handle, PSM_CONTROL, 0x50);
        self.controller_opens(handle, PSM_INTERRUPT, 0x51);
    }
}

#[test]
fn an_adapter_that_needs_no_firmware_comes_up_listening() {
    let rig = Rig::new(Keys::default(), false, None);
    assert_eq!(
        rig.notes,
        [Note::Ready {
            address: [1, 2, 3, 4, 5, 6],
            firmware: false
        }]
    );
    assert!(rig.sent(op::RTK_DOWNLOAD).is_empty());
    // Pairing without a PIN is on, sniff mode is not allowed, and it listens for connections.
    assert_eq!(rig.sent(op::WRITE_SIMPLE_PAIRING_MODE), [&vec![1]]);
    assert_eq!(
        rig.sent(op::WRITE_DEFAULT_LINK_POLICY_SETTINGS),
        [&vec![1, 0]]
    );
    assert_eq!(rig.sent(op::WRITE_SCAN_ENABLE), [&vec![2]]);
    assert!(rig.sent(op::INQUIRY).is_empty());
}

/// A firmware file with one patch, for the ROM version the stand-in adapter reports.
fn firmware(patch_len: usize) -> Vec<u8> {
    let mut f = b"Realtech".to_vec();
    f.extend_from_slice(&1u32.to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&2u16.to_le_bytes());
    f.extend_from_slice(&(patch_len as u16).to_le_bytes());
    f.extend_from_slice(&22u32.to_le_bytes());
    f.extend(std::iter::repeat_n(0x5A, patch_len));
    f.extend_from_slice(&[0x51, 0x04, 0xFD, 0x77]);
    f
}

#[test]
fn an_rtl8761b_on_its_rom_gets_its_firmware_first() {
    let rig = Rig::new(Keys::default(), true, Some(firmware(600)));
    assert_eq!(rig.downloaded, 3);
    assert_eq!(rig.sent(op::RESET).len(), 2);
    assert_eq!(
        rig.notes,
        [Note::Ready {
            address: [1, 2, 3, 4, 5, 6],
            firmware: true
        }]
    );
}

#[test]
fn without_the_firmware_file_such_an_adapter_is_said_to_be_unusable() {
    let rig = Rig::new(Keys::default(), true, None);
    assert!(matches!(&rig.notes[..], [Note::Failed(why)] if why.contains("firmware")));
    assert!(!rig.host.is_up());
    let bad = Rig::new(Keys::default(), true, Some(b"not firmware".to_vec()));
    assert!(matches!(&bad.notes[..], [Note::Failed(_)]));
}

#[test]
fn an_answer_left_over_from_before_does_not_stop_the_start() {
    // Seen on the real adapter: a reset answered twice, the second after the next command.
    let mut host = Host::new(Keys::default(), None, None);
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::RESET)
    );
    host.event(&complete(op::RESET, &[0]), 0);
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::READ_LOCAL_VERSION)
    );
    host.event(&complete(op::RESET, &[0]), 0);
    assert_eq!(host.next_note(), None);
    host.event(
        &complete(
            op::READ_LOCAL_VERSION,
            &[0, 0x0A, 0xC6, 0xDF, 0x0A, 0x5D, 0x00, 0x22, 0xD9],
        ),
        0,
    );
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::READ_BD_ADDR)
    );
}

#[test]
fn an_adapter_that_stops_answering_is_given_up_on() {
    let mut host = Host::new(Keys::default(), None, None);
    assert!(host.next_packet().is_some());
    // The clock is the Mac's uptime: the first time told is not a wait since zero.
    let start = 900_000 * MS;
    host.tick(start);
    // The first reset is sent again a few times, a second apart, before giving up.
    let mut resets = 1;
    let mut now = start;
    while now < start + 12_000 * MS {
        now += 500 * MS;
        host.tick(now);
        while let Some((_, packet)) = host.next_packet() {
            assert_eq!(hci::command_opcode(&packet), op::RESET);
            resets += 1;
        }
        if now < start + 4_000 * MS {
            assert!(!matches!(host.next_note(), Some(Note::Failed(_))));
        }
    }
    assert_eq!(resets, 4);
    let mut failed = false;
    while let Some(note) = host.next_note() {
        failed |= matches!(note, Note::Failed(_));
    }
    assert!(failed);
}

#[test]
fn a_first_reset_that_gets_no_answer_is_sent_again() {
    // Seen on the real adapter, from the app: the first command of a start fell on an
    // adapter not yet awake and was never answered; the start after it went through.
    let mut host = Host::new(Keys::default(), None, None);
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::RESET)
    );
    host.tick(MS);
    host.tick(1_200 * MS);
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::RESET)
    );
    host.event(&complete(op::RESET, &[0]), 1_300 * MS);
    assert_eq!(
        host.next_packet().map(|p| hci::command_opcode(&p.1)),
        Some(op::READ_LOCAL_VERSION)
    );
    // A late answer to the first one changes nothing.
    host.event(&complete(op::RESET, &[0]), 1_400 * MS);
    host.tick(3_000 * MS);
    assert_eq!(host.next_packet(), None);
    while let Some(note) = host.next_note() {
        assert!(!matches!(note, Note::Failed(_)));
    }
}

#[test]
fn a_paired_controller_that_connects_is_led_kept_awake_and_passes_its_reports() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    // Accepted as it comes (the lead is asked for later), and answered with its key.
    assert_eq!(rig.sent(op::ACCEPT_CONNECTION_REQUEST)[0][6], 0x01);
    assert_eq!(&rig.sent(op::LINK_KEY_REQUEST_REPLY)[0][6..], &[7; 16]);
    // No sniff, hold or park, and no role switch back.
    assert_eq!(
        rig.sent(op::WRITE_LINK_POLICY_SETTINGS),
        [&vec![0x0C, 0x00, 0x00, 0x00]]
    );
    assert!(rig.sent(op::SWITCH_ROLE).is_empty());
    assert!(
        rig.sent(op::AUTHENTICATION_REQUESTED).is_empty(),
        "it authenticates by itself"
    );
    assert!(rig.notes.is_empty());

    rig.controller_opens(0x0C, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0C, PSM_INTERRUPT, 0x51);
    assert_eq!(
        rig.notes,
        [Note::Connected {
            hand: Hand::Left,
            address: LEFT
        }]
    );
    assert_eq!(rig.host.connected(), [Hand::Left]);

    // An input report: HID's header off, the report's id first.
    rig.clear();
    rig.acl(&frame(0x0C, CID_INTERRUPT, &[0xA1, 0x31, 1, 2, 3]));
    assert_eq!(
        rig.notes,
        [Note::Report {
            hand: Hand::Left,
            bytes: vec![0x31, 1, 2, 3]
        }]
    );

    // An output report goes to the controller's interrupt channel, a feature read to its control one.
    rig.clear();
    assert!(rig.host.send_output(Hand::Left, &[0x31, 9, 9]));
    assert!(rig.host.get_feature(Hand::Left, 0x05, 64));
    assert!(rig.host.set_feature(Hand::Left, &[0x08, 1]));
    assert!(!rig.host.send_output(Hand::Right, &[0x31]));
    rig.pump();
    let bodies: Vec<Vec<u8>> = rig
        .data
        .iter()
        .map(|d| hci::parse_acl(d).unwrap().2.to_vec())
        .collect();
    assert_eq!(bodies[0], [4, 0, 0x51, 0, 0xA2, 0x31, 9, 9]);
    assert_eq!(bodies[1], [4, 0, 0x50, 0, 0x4B, 0x05, 64, 0]);
    assert_eq!(bodies[2], [3, 0, 0x50, 0, 0x53, 0x08, 1]);
    rig.acl(&frame(0x0C, CID_CONTROL, &[0xA3, 0x05, 4, 4]));
    assert_eq!(
        rig.notes,
        [Note::Feature {
            hand: Hand::Left,
            bytes: vec![0x05, 4, 4]
        }]
    );
}

#[test]
fn a_device_the_adapter_never_paired_with_is_turned_away() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    let mut request = RIGHT.to_vec();
    request.extend_from_slice(&[0x08, 0x25, 0x00, 0x01]);
    rig.event(ev::CONNECTION_REQUEST, &request);
    assert!(rig.sent(op::ACCEPT_CONNECTION_REQUEST).is_empty());
    assert_eq!(rig.sent(op::REJECT_CONNECTION_REQUEST).len(), 1);
}

#[test]
fn the_lead_is_not_asked_of_a_reconnecting_controller_before_its_link_is_encrypted() {
    // Seen on the real controllers: asked to give up the lead as its connection was accepted,
    // a paired controller hung up at once (reason 0x13), at every press of PS.
    let mut rig = Rig::up(vec![key(RIGHT, RIGHT_NAME)]);
    let mut request = RIGHT.to_vec();
    request.extend_from_slice(&[0x08, 0x25, 0x00, 0x01]);
    rig.event(ev::CONNECTION_REQUEST, &request);
    assert_eq!(
        rig.sent(op::ACCEPT_CONNECTION_REQUEST)[0][6],
        0x01,
        "the controller keeps the lead"
    );
    let mut done = vec![0, 0x0D, 0x00];
    done.extend_from_slice(&RIGHT);
    done.extend_from_slice(&[0x01, 0x00]);
    rig.event(ev::CONNECTION_COMPLETE, &done);
    rig.wait(200 * MS);
    assert!(rig.sent(op::SWITCH_ROLE).is_empty());
    rig.wait(400 * MS);
    assert_eq!(rig.sent(op::AUTHENTICATION_REQUESTED).len(), 1);
    assert!(rig.sent(op::SWITCH_ROLE).is_empty());
    rig.event(ev::ENCRYPTION_CHANGE, &[0, 0x0D, 0x00, 1]);
    rig.wait(50 * MS);
    assert_eq!(rig.sent(op::SWITCH_ROLE).len(), 1);
}

#[test]
fn a_channel_asked_for_before_the_link_is_encrypted_waits_instead_of_being_refused() {
    // Seen on the real controllers: a paired one asks for its channels the moment it connects;
    // refused "not before encryption", it hung up at once, at every press of PS.
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    let mut request = LEFT.to_vec();
    request.extend_from_slice(&[0x08, 0x25, 0x00, 0x01]);
    rig.event(ev::CONNECTION_REQUEST, &request);
    let mut done = vec![0, 0x0C, 0x00];
    done.extend_from_slice(&LEFT);
    done.extend_from_slice(&[0x01, 0x00]);
    rig.event(ev::CONNECTION_COMPLETE, &done);
    // Its request for the control channel, 20 ms in.
    rig.wait(20 * MS);
    let mut ask = PSM_CONTROL.to_le_bytes().to_vec();
    ask.extend_from_slice(&0x50u16.to_le_bytes());
    rig.acl(&frame(0x0C, CID_SIGNALING, &signal(0x02, 9, &ask)));
    let answers: Vec<_> = rig.signals().into_iter().filter(|s| s.0 == 0x03).collect();
    assert_eq!(answers.len(), 1);
    assert_eq!(
        &answers[0].2[4..8],
        &[1, 0, 1, 0],
        "pending, for authentication"
    );
    assert_eq!(
        rig.sent(op::AUTHENTICATION_REQUESTED).len(),
        1,
        "asked for at once"
    );
    assert!(
        rig.signals().iter().all(|s| s.0 != 0x04),
        "nothing configured yet"
    );

    rig.event(ev::ENCRYPTION_CHANGE, &[0, 0x0C, 0x00, 1]);
    let answers: Vec<_> = rig.signals().into_iter().filter(|s| s.0 == 0x03).collect();
    assert_eq!(answers.len(), 2);
    assert_eq!(
        (answers[1].1, &answers[1].2[4..8]),
        (9, &[0u8, 0, 0, 0][..]),
        "then accepted, under its request's id"
    );
    assert!(rig.signals().iter().any(|s| s.0 == 0x04), "and configured");
}

#[test]
fn a_reconnecting_controller_finds_a_service_directory_with_nothing_in_it() {
    // Seen on the real controllers: a paired one looks into the host's service directory the
    // moment it connects, before anything is encrypted; with that channel refused ("no such
    // service") it hung up at once, at every press of PS.
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    let mut request = LEFT.to_vec();
    request.extend_from_slice(&[0x08, 0x25, 0x00, 0x01]);
    rig.event(ev::CONNECTION_REQUEST, &request);
    let mut done = vec![0, 0x0C, 0x00];
    done.extend_from_slice(&LEFT);
    done.extend_from_slice(&[0x01, 0x00]);
    rig.event(ev::CONNECTION_COMPLETE, &done);

    let mut ask = PSM_DIRECTORY.to_le_bytes().to_vec();
    ask.extend_from_slice(&0x60u16.to_le_bytes());
    rig.acl(&frame(0x0C, CID_SIGNALING, &signal(0x02, 3, &ask)));
    let answer = rig
        .signals()
        .into_iter()
        .find(|s| s.0 == 0x03)
        .expect("answered");
    assert_eq!(&answer.2[4..8], &[0, 0, 0, 0], "opened, encrypted or not");
    let ours = u16::from_le_bytes([answer.2[0], answer.2[1]]);
    // Both sides configure it.
    let mut config = ours.to_le_bytes().to_vec();
    config.extend_from_slice(&[0, 0]);
    rig.acl(&frame(0x0C, CID_SIGNALING, &signal(0x04, 4, &config)));
    let theirs = rig
        .signals()
        .into_iter()
        .find(|s| s.0 == 0x04)
        .expect("our configuration");
    let mut taken = ours.to_le_bytes().to_vec();
    taken.extend_from_slice(&[0, 0, 0, 0]);
    rig.acl(&frame(0x0C, CID_SIGNALING, &signal(0x05, theirs.1, &taken)));

    // A search with attributes (transaction 0x0102): an empty list comes back on its channel.
    rig.data.clear();
    rig.acl(&frame(
        0x0C,
        ours,
        &[0x06, 0x01, 0x02, 0x00, 0x03, 0x35, 0x00, 0x00],
    ));
    let sent = rig.data.last().expect("an answer");
    assert_eq!(
        &sent[4..],
        &[
            10, 0, 0x60, 0, 0x07, 0x01, 0x02, 0x00, 0x05, 0x00, 0x02, 0x35, 0x00, 0x00
        ]
    );
    // A plain search: nothing found.
    rig.acl(&frame(0x0C, ours, &[0x02, 0x00, 0x09, 0x00, 0x00]));
    assert_eq!(
        &rig.data.last().unwrap()[8..],
        &[0x03, 0x00, 0x09, 0x00, 0x05, 0, 0, 0, 0, 0]
    );
    // And the link is not counted as a controller in use until its own channels are open.
    assert!(rig.notes.is_empty());
}

#[test]
fn a_link_the_adapter_does_not_lead_is_asked_for_until_it_does() {
    let mut rig = Rig::up(vec![key(RIGHT, RIGHT_NAME)]);
    // The first request for the lead is refused: the link is still busy.
    rig.refuse = Some((op::SWITCH_ROLE, 0x0C));
    rig.connects(RIGHT, 0x0D, false);
    rig.controller_opens(0x0D, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0D, PSM_INTERRUPT, 0x51);
    assert_eq!(rig.sent(op::SWITCH_ROLE).len(), 1);
    assert!(rig.sent(op::WRITE_LINK_POLICY_SETTINGS).is_empty());
    rig.wait(100 * MS);
    assert_eq!(rig.sent(op::SWITCH_ROLE).len(), 1, "not again at once");
    rig.wait(400 * MS);
    assert_eq!(rig.sent(op::SWITCH_ROLE).len(), 2);
    // Its channels are open meanwhile, but it is announced only once the adapter leads.
    assert!(rig.notes.is_empty());
    let mut role = vec![0];
    role.extend_from_slice(&RIGHT);
    role.push(0x00);
    rig.event(ev::ROLE_CHANGE, &role);
    assert_eq!(rig.sent(op::WRITE_LINK_POLICY_SETTINGS).len(), 1);
    assert_eq!(
        rig.notes,
        [Note::Connected {
            hand: Hand::Right,
            address: RIGHT
        }]
    );
}

#[test]
fn a_controller_that_opens_nothing_gets_its_channels_opened() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    assert!(
        rig.signals().is_empty(),
        "it is given time to open them itself"
    );
    rig.wait(500 * MS);
    rig.host_opens(0x0C, PSM_CONTROL, 0x60);
    rig.wait(50 * MS);
    rig.host_opens(0x0C, PSM_INTERRUPT, 0x61);
    rig.wait(50 * MS);
    assert_eq!(
        rig.notes,
        [Note::Connected {
            hand: Hand::Left,
            address: LEFT
        }]
    );
}

#[test]
fn a_controller_in_pairing_mode_is_paired_only_when_asked_and_its_key_kept() {
    let mut rig = Rig::up(vec![]);
    let mut result = vec![1];
    result.extend_from_slice(&RIGHT);
    result.extend_from_slice(&[0x01, 0x00, 0x08, 0x25, 0x00, 0x00, 0x00, 0xC8]);
    result.push(1 + RIGHT_NAME.len() as u8);
    result.push(0x09);
    result.extend_from_slice(RIGHT_NAME.as_bytes());
    result.resize(1 + 14 + 240, 0);

    // Not asked: nothing is looked for, and an answer is not acted on.
    rig.event(ev::EXTENDED_INQUIRY_RESULT, &result);
    assert!(rig.sent(op::INQUIRY).is_empty() && rig.sent(op::CREATE_CONNECTION).is_empty());

    rig.host.set_pairing(true);
    rig.pump();
    assert_eq!(rig.sent(op::INQUIRY).len(), 1);
    // Something that is not a Sense controller is left alone.
    let mut other = result.clone();
    other[16..16 + 11].copy_from_slice(b"A Televisio");
    rig.event(ev::EXTENDED_INQUIRY_RESULT, &other);
    assert!(rig.sent(op::CREATE_CONNECTION).is_empty());

    rig.event(ev::EXTENDED_INQUIRY_RESULT, &result);
    assert_eq!(rig.notes, [Note::Pairing { address: RIGHT }]);
    assert_eq!(rig.sent(op::INQUIRY_CANCEL).len(), 1);
    assert_eq!(&rig.sent(op::CREATE_CONNECTION)[0][..6], &RIGHT);

    let mut done = vec![0, 0x0E, 0x00];
    done.extend_from_slice(&RIGHT);
    done.extend_from_slice(&[0x01, 0x00]);
    rig.event(ev::CONNECTION_COMPLETE, &done);
    // We made the link, so we lead it and start its authentication ourselves.
    assert!(rig.sent(op::SWITCH_ROLE).is_empty());
    assert_eq!(rig.sent(op::AUTHENTICATION_REQUESTED), [&vec![0x0E, 0x00]]);
    rig.event(ev::LINK_KEY_REQUEST, &RIGHT);
    assert_eq!(rig.sent(op::LINK_KEY_REQUEST_NEGATIVE_REPLY).len(), 1);
    rig.event(ev::IO_CAPABILITY_REQUEST, &RIGHT);
    assert_eq!(
        &rig.sent(op::IO_CAPABILITY_REQUEST_REPLY)[0][6..],
        &[0x03, 0x00, 0x04]
    );
    let mut confirm = RIGHT.to_vec();
    confirm.extend_from_slice(&[0, 0, 0, 0]);
    rig.event(ev::USER_CONFIRMATION_REQUEST, &confirm);
    assert_eq!(rig.sent(op::USER_CONFIRMATION_REQUEST_REPLY).len(), 1);
    let mut notification = RIGHT.to_vec();
    notification.extend_from_slice(&[0xAB; 16]);
    notification.push(4);
    rig.clear();
    rig.event(ev::LINK_KEY_NOTIFICATION, &notification);
    assert_eq!(rig.notes, [Note::KeysChanged]);
    assert_eq!(
        rig.host.keys().0,
        [Key {
            address: RIGHT,
            key: [0xAB; 16],
            kind: 4,
            name: RIGHT_NAME.to_string()
        }]
    );
    rig.event(ev::AUTHENTICATION_COMPLETE, &[0, 0x0E, 0x00]);
    assert_eq!(
        rig.sent(op::SET_CONNECTION_ENCRYPTION),
        [&vec![0x0E, 0x00, 0x01]]
    );
    rig.event(ev::ENCRYPTION_CHANGE, &[0, 0x0E, 0x00, 1]);
    // A controller we paged opens nothing itself: its channels are asked for at once.
    rig.host_opens(0x0E, PSM_CONTROL, 0x70);
    rig.host_opens(0x0E, PSM_INTERRUPT, 0x71);
    assert!(rig.notes.contains(&Note::Connected {
        hand: Hand::Right,
        address: RIGHT
    }));
}

#[test]
fn a_key_the_controller_no_longer_holds_is_forgotten() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    rig.clear();
    // Its authentication fails: the key is missing on its side (paired with the Mac since).
    rig.event(ev::AUTHENTICATION_COMPLETE, &[0x06, 0x0C, 0x00]);
    assert_eq!(rig.notes, [Note::KeysChanged]);
    assert!(rig.host.keys().0.is_empty());
}

#[test]
fn the_adapter_listens_while_a_controller_is_missing_and_not_once_both_are_there() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME), key(RIGHT, RIGHT_NAME)]);
    rig.host.set_pairing(true);
    rig.pump();
    rig.ready(LEFT, 0x0C);
    assert!(
        rig.sent(op::WRITE_SCAN_ENABLE).is_empty(),
        "one may still come"
    );
    rig.ready(RIGHT, 0x0D);
    assert_eq!(rig.sent(op::WRITE_SCAN_ENABLE), [&vec![0]]);
    assert_eq!(
        rig.sent(op::INQUIRY_CANCEL).len(),
        1,
        "and it stops looking, which takes radio time"
    );
    assert_eq!(rig.host.connected(), [Hand::Left, Hand::Right]);

    rig.clear();
    rig.event(ev::DISCONNECTION_COMPLETE, &[0, 0x0C, 0x00, 0x13]);
    assert_eq!(rig.notes, [Note::Disconnected { hand: Hand::Left }]);
    assert_eq!(rig.sent(op::WRITE_SCAN_ENABLE), [&vec![2]]);
    assert_eq!(rig.host.connected(), [Hand::Right]);
}

#[test]
fn a_report_that_arrives_in_pieces_is_put_together() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.ready(LEFT, 0x0C);
    rig.clear();
    let whole = frame(0x0C, CID_INTERRUPT, &[0xA1, 0x31, 1, 2, 3, 4, 5, 6]);
    let (_, _, bytes) = hci::parse_acl(&whole).unwrap();
    rig.acl(&hci::acl(0x0C, true, &bytes[..5]));
    assert!(rig.notes.is_empty());
    rig.acl(&hci::acl(0x0C, false, &bytes[5..9]));
    rig.acl(&hci::acl(0x0C, false, &bytes[9..]));
    assert_eq!(
        rig.notes,
        [Note::Report {
            hand: Hand::Left,
            bytes: vec![0x31, 1, 2, 3, 4, 5, 6]
        }]
    );
    // The end of a frame whose start was lost is dropped, and the next whole one is taken.
    rig.clear();
    rig.acl(&hci::acl(0x0C, false, &[9, 9, 9]));
    rig.acl(&frame(0x0C, CID_INTERRUPT, &[0xA1, 0x31, 7]));
    assert_eq!(
        rig.notes,
        [Note::Report {
            hand: Hand::Left,
            bytes: vec![0x31, 7]
        }]
    );
}

#[test]
fn the_host_never_sends_more_than_the_adapter_has_room_for() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.ready(LEFT, 0x0C);
    rig.clear();
    // The stand-in adapter holds 8 packets, and now reports none as sent.
    rig.hold = true;
    for _ in 0..20 {
        rig.host.send_output(Hand::Left, &[0x31, 0]);
    }
    rig.pump();
    let first = rig.data.len();
    assert_eq!(first, 8);
    rig.event(ev::NUMBER_OF_COMPLETED_PACKETS, &[1, 0x0C, 0x00, 5, 0]);
    assert_eq!(rig.data.len(), first + 5);
}

#[test]
fn the_paired_controllers_survive_being_written_down() {
    let keys = Keys(vec![
        key(LEFT, LEFT_NAME),
        Key {
            address: RIGHT,
            key: [0xF0; 16],
            kind: 5,
            name: String::new(),
        },
    ]);
    assert_eq!(Keys::from_text(&keys.to_text()), keys);
    assert_eq!(Keys::from_text("nonsense\n11:22 00 4 x\n"), Keys::default());
}

#[test]
fn forgetting_a_controller_drops_its_key_and_its_link() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.ready(LEFT, 0x0C);
    rig.clear();
    rig.host.forget(&LEFT);
    rig.pump();
    assert_eq!(rig.notes, [Note::KeysChanged]);
    assert!(rig.host.keys().0.is_empty());
    assert_eq!(rig.sent(op::DISCONNECT).len(), 1);
}

/// The adapter's word on a request to poll a link often.
fn qos_complete(status: u8, handle: u16, latency_us: u32) -> Vec<u8> {
    let mut p = vec![status];
    p.extend_from_slice(&handle.to_le_bytes());
    p.extend_from_slice(&[0x00, 0x02]);
    p.extend_from_slice(&0u32.to_le_bytes());
    p.extend_from_slice(&0u32.to_le_bytes());
    p.extend_from_slice(&latency_us.to_le_bytes());
    p.extend_from_slice(&u32::MAX.to_le_bytes());
    p
}

fn latency_asked(command: &[u8]) -> (u16, u32) {
    // Handle, flags, service type, token rate, peak bandwidth, latency.
    (
        u16::from_le_bytes([command[0], command[1]]),
        u32::from_le_bytes([command[12], command[13], command[14], command[15]]),
    )
}

// The 24 ms holes in one hand's reports (docs/sense-adapter.md): a link left at the
// adapter's default poll interval, 25 ms, is left alone that long whenever its controller
// has no report ready at a poll.
#[test]
fn an_announced_controllers_link_is_asked_to_be_polled_often() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    assert!(
        rig.sent(op::QOS_SETUP).is_empty(),
        "not while the link is still being set up"
    );
    rig.controller_opens(0x0C, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0C, PSM_INTERRUPT, 0x51);
    let asked = rig.sent(op::QOS_SETUP);
    assert_eq!(asked.len(), 1);
    assert_eq!(latency_asked(asked[0]), (0x0C, POLL_LATENCIES_US[0]));
    assert_eq!(asked[0][3], 0x02, "guaranteed, so the latency counts");
    rig.event(ev::QOS_SETUP_COMPLETE, &qos_complete(0, 0x0C, 3_750));
    rig.wait(2_000 * MS);
    assert_eq!(rig.sent(op::QOS_SETUP).len(), 1, "accepted: asked once");
}

#[test]
fn a_poll_interval_the_adapter_refuses_is_followed_by_the_next_and_then_left() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    // Refused at once the first time, and by its completion event every time after.
    rig.refuse = Some((op::QOS_SETUP, 0x12));
    rig.controller_opens(0x0C, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0C, PSM_INTERRUPT, 0x51);
    rig.wait(100 * MS);
    for n in 2..=POLL_LATENCIES_US.len() {
        let asked = rig.sent(op::QOS_SETUP);
        assert_eq!(asked.len(), n);
        assert_eq!(latency_asked(asked[n - 1]).1, POLL_LATENCIES_US[n - 1]);
        rig.event(ev::QOS_SETUP_COMPLETE, &qos_complete(0x12, 0x0C, 0));
        rig.wait(100 * MS);
    }
    rig.wait(5_000 * MS);
    assert_eq!(rig.sent(op::QOS_SETUP).len(), POLL_LATENCIES_US.len());
    // The controller stays connected whatever the adapter said.
    assert!(
        rig.notes
            .iter()
            .all(|n| !matches!(n, Note::Disconnected { .. }))
    );
}

#[test]
fn each_of_two_controllers_gets_its_own_request_and_none_when_switched_off() {
    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME), key(RIGHT, RIGHT_NAME)]);
    rig.connects(LEFT, 0x0C, true);
    rig.controller_opens(0x0C, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0C, PSM_INTERRUPT, 0x51);
    rig.event(ev::QOS_SETUP_COMPLETE, &qos_complete(0, 0x0C, 3_750));
    rig.connects(RIGHT, 0x0D, true);
    rig.controller_opens(0x0D, PSM_CONTROL, 0x52);
    rig.controller_opens(0x0D, PSM_INTERRUPT, 0x53);
    let asked: Vec<u16> = rig
        .sent(op::QOS_SETUP)
        .iter()
        .map(|c| latency_asked(c).0)
        .collect();
    assert_eq!(asked, [0x0C, 0x0D]);

    let mut rig = Rig::up(vec![key(LEFT, LEFT_NAME)]);
    rig.host.quick_poll = false;
    rig.connects(LEFT, 0x0C, true);
    rig.controller_opens(0x0C, PSM_CONTROL, 0x50);
    rig.controller_opens(0x0C, PSM_INTERRUPT, 0x51);
    rig.wait(1_000 * MS);
    assert!(rig.sent(op::QOS_SETUP).is_empty());
}
