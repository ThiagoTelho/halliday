//! The Bluetooth host for Sense controllers on an adapter of Halliday's own: a state machine
//! with no I/O and no clock of its own. The adapter's packets and the time go in (`event`,
//! `acl`, `tick`); packets for the adapter (`next_packet`) and `Note`s for the app come out.
//!
//! What it does, in order: brings the adapter up (Realtek's firmware first when it runs its
//! ROM), listens for controllers that already know it (PS pressed), looks for controllers in
//! pairing mode when asked (`set_pairing`), pairs without a PIN and keeps the link key
//! (`Keys`), takes the lead of every link (as the secondary on two links the adapter splits
//! its time between them: a 24 ms hole in the reports every 44 ms), forbids sniff mode, opens
//! or accepts the HID profile's two channels, asks for each link to be polled often
//! (`POLL_LATENCIES_US`) and passes reports both ways.

use super::hci::{self, Address, ev, op};
use super::realtek;
use std::collections::VecDeque;

/// A Sense controller's two product names end in "(L)" and "(R)".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Left,
    Right,
}

impl Hand {
    pub fn from_name(name: &str) -> Option<Hand> {
        if !name.contains("Sense") {
            return None;
        }
        if name.contains("(L)") {
            Some(Hand::Left)
        } else if name.contains("(R)") {
            Some(Hand::Right)
        } else {
            None
        }
    }

    pub fn index(self) -> usize {
        match self {
            Hand::Left => 0,
            Hand::Right => 1,
        }
    }
}

/// A controller the adapter has paired with: what a reconnection needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub address: Address,
    pub key: [u8; 16],
    pub kind: u8,
    pub name: String,
}

/// The paired controllers. Kept by the app in a file of its own (`to_text` / `from_text`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keys(pub Vec<Key>);

impl Keys {
    /// A line a controller: address, link key, key type, name.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for k in &self.0 {
            let key: String = k.key.iter().map(|b| format!("{b:02x}")).collect();
            out.push_str(&format!(
                "{} {} {} {}\n",
                hci::address_text(&k.address),
                key,
                k.kind,
                k.name
            ));
        }
        out
    }

    pub fn from_text(text: &str) -> Keys {
        let mut keys = Vec::new();
        for line in text.lines() {
            let mut parts = line.splitn(4, ' ');
            let (Some(address), Some(key), Some(kind)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let name = parts.next().unwrap_or("").to_string();
            let Some(address) = hci::parse_address(address) else {
                continue;
            };
            if key.len() != 32 {
                continue;
            }
            let mut bytes = [0u8; 16];
            let ok = (0..16).all(|i| match u8::from_str_radix(&key[2 * i..2 * i + 2], 16) {
                Ok(b) => {
                    bytes[i] = b;
                    true
                }
                Err(_) => false,
            });
            let Ok(kind) = kind.parse() else { continue };
            if ok {
                keys.push(Key {
                    address,
                    key: bytes,
                    kind,
                    name,
                });
            }
        }
        Keys(keys)
    }

    fn get(&self, address: &Address) -> Option<&Key> {
        self.0.iter().find(|k| &k.address == address)
    }

    fn put(&mut self, key: Key) {
        self.0.retain(|k| k.address != key.address);
        self.0.push(key);
    }
}

/// What the host tells the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// The adapter is up and listening. `firmware` says its firmware was loaded just now.
    Ready {
        address: Address,
        firmware: bool,
    },
    /// The adapter cannot be used (the text says why): nothing more will happen.
    Failed(String),
    /// A controller's two channels are open: its reports follow.
    Connected {
        hand: Hand,
        address: Address,
    },
    Disconnected {
        hand: Hand,
    },
    /// An input report as macOS would give it: the report's id first.
    Report {
        hand: Hand,
        bytes: Vec<u8>,
    },
    /// A feature report's answer, its id first.
    Feature {
        hand: Hand,
        bytes: Vec<u8>,
    },
    /// The paired controllers changed: `Host::keys` is to be saved.
    KeysChanged,
    /// A controller in pairing mode was seen and is being paired.
    Pairing {
        address: Address,
    },
    /// Something worth a log line. Never an address or a key.
    Log(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Reset,
    Version,
    RomVersion,
    Download(usize),
    ResetLoaded,
    VersionLoaded,
    Address,
    Buffers,
    EventMask,
    SimplePairing,
    InquiryMode,
    Class,
    Name,
    LinkPolicy,
    Scan,
    Up,
    Failed,
}

impl Step {
    /// The command whose answer the step waits for.
    fn asks(self) -> Option<u16> {
        Some(match self {
            Step::Reset | Step::ResetLoaded => op::RESET,
            Step::Version | Step::VersionLoaded => op::READ_LOCAL_VERSION,
            Step::RomVersion => op::RTK_READ_ROM_VERSION,
            Step::Download(_) => op::RTK_DOWNLOAD,
            Step::Address => op::READ_BD_ADDR,
            Step::Buffers => op::READ_BUFFER_SIZE,
            Step::EventMask => op::SET_EVENT_MASK,
            Step::SimplePairing => op::WRITE_SIMPLE_PAIRING_MODE,
            Step::InquiryMode => op::WRITE_INQUIRY_MODE,
            Step::Class => op::WRITE_CLASS_OF_DEVICE,
            Step::Name => op::WRITE_LOCAL_NAME,
            Step::LinkPolicy => op::WRITE_DEFAULT_LINK_POLICY_SETTINGS,
            Step::Scan => op::WRITE_SCAN_ENABLE,
            Step::Up | Step::Failed => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Channel {
    Closed,
    /// We asked for it (our connection request's id) and wait for the controller's answer.
    Asked(u8),
    /// The controller asked for it (its request's id) before the link was encrypted: told to
    /// wait, and answered once it is.
    Held(u8),
    /// It exists on both sides; `ours`/`theirs`: whose configuration has been agreed.
    Configuring {
        ours: bool,
        theirs: bool,
    },
    Open,
}

/// One L2CAP channel of a link: our id for it and the controller's.
#[derive(Debug, Clone, Copy)]
struct Chan {
    state: Channel,
    local: u16,
    remote: u16,
}

const PSM_CONTROL: u16 = 0x11;
const PSM_INTERRUPT: u16 = 0x13;
const CID_CONTROL: u16 = 0x40;
const CID_INTERRUPT: u16 = 0x41;
const CID_SIGNALING: u16 = 0x01;
/// The service directory (SDP): a paired controller asks for it the moment it connects, before
/// anything is encrypted, and hangs up when there is none (seen on the real ones). Halliday
/// offers nothing in it: every search is answered "nothing found".
const PSM_DIRECTORY: u16 = 0x01;
const CID_DIRECTORY: u16 = 0x42;

/// How long a controller that connected by itself gets to start what it starts itself (its
/// authentication, its channels) before the host does it.
const PATIENCE_NS: i64 = 400_000_000;
/// A refused request (the link busy with something else) is made again after this long.
const RETRY_NS: i64 = 400_000_000;
const TRIES: u8 = 8;

/// How long a link may go unpolled, in microseconds, asked of the adapter once a controller
/// is announced (HCI QoS Setup; the adapter makes it the link's poll interval, whose
/// default is 40 slots, 25 ms). A controller makes a report only when it can send one, about
/// every 2.5 ms with two controllers; when it has none ready at a poll the adapter leaves
/// the link alone until that interval is up and gives the other controller every slot: a
/// 24 ms hole in one hand's reports, about three a second (captures of play, 2026-12-08:
/// the other hand sent 16 to 18 reports inside each hole, twice its usual rate). The
/// shortest interval Bluetooth allows is 6 slots, 3.75 ms; an adapter that refuses one
/// figure is asked for the next, and one that refuses all keeps its default.
pub const POLL_LATENCIES_US: [u32; 4] = [2_500, 3_750, 5_000, 10_000];

struct Link {
    handle: u16,
    address: Address,
    /// We paged it (a controller in pairing mode), not it us.
    outgoing: bool,
    since_ns: i64,
    central: bool,
    role_tries: u8,
    role_at_ns: i64,
    role_asked: bool,
    policy_set: bool,
    /// Which of `POLL_LATENCIES_US` is next to ask for, whether one is being asked, and
    /// whether the asking is over (accepted, or all refused).
    poll_rung: usize,
    poll_asked: bool,
    poll_done: bool,
    encrypted: bool,
    auth_asked: bool,
    auth_at_ns: i64,
    auth_tries: u8,
    encrypted_at_ns: i64,
    name: Option<String>,
    name_asked: bool,
    control: Chan,
    interrupt: Chan,
    /// The service directory (SDP) the controller looks into as it connects.
    directory: Chan,
    announced: bool,
    /// The pieces of an L2CAP frame still arriving.
    partial: Vec<u8>,
    next_id: u8,
}

impl Link {
    fn hand(&self) -> Option<Hand> {
        self.name.as_deref().and_then(Hand::from_name)
    }
}

/// The host. See the module's description.
pub struct Host {
    step: Step,
    firmware: Option<Vec<u8>>,
    config: Option<Vec<u8>>,
    fragments: Vec<Vec<u8>>,
    loaded: bool,
    address: Address,
    keys: Keys,
    links: Vec<Link>,
    commands: VecDeque<Vec<u8>>,
    /// The command sent and not yet answered.
    waiting: Option<u16>,
    waiting_since_ns: i64,
    /// How many times the first reset was sent again.
    reset_again: u8,
    data: VecDeque<Vec<u8>>,
    /// ACL packets the adapter can still take, and the largest it takes.
    credits: u16,
    acl_max: usize,
    notes: VecDeque<Note>,
    pairing: bool,
    inquiring: bool,
    /// The controller being paged, until its connection completes.
    paging: Option<Address>,
    scan: u8,
    acl_total: u16,
    /// Names heard in the inquiry, and roles told before the connection's own event.
    heard: Vec<(Address, String)>,
    roles: Vec<(Address, bool)>,
    now_ns: i64,
    /// Ask for each link to be polled often (on; off to compare).
    pub quick_poll: bool,
}

impl Host {
    /// `firmware` and `config`: Realtek's files for an RTL8761B, used only when the adapter
    /// turns out to be one running its ROM.
    pub fn new(keys: Keys, firmware: Option<Vec<u8>>, config: Option<Vec<u8>>) -> Host {
        let mut host = Host {
            step: Step::Reset,
            firmware,
            config,
            fragments: Vec::new(),
            loaded: false,
            address: [0; 6],
            keys,
            links: Vec::new(),
            commands: VecDeque::new(),
            waiting: None,
            waiting_since_ns: 0,
            reset_again: 0,
            data: VecDeque::new(),
            credits: 0,
            acl_max: 27,
            notes: VecDeque::new(),
            pairing: false,
            inquiring: false,
            paging: None,
            scan: 0xFF,
            acl_total: 0,
            heard: Vec::new(),
            roles: Vec::new(),
            now_ns: 0,
            quick_poll: true,
        };
        host.send(op::RESET, &[]);
        host
    }

    pub fn keys(&self) -> &Keys {
        &self.keys
    }

    pub fn is_up(&self) -> bool {
        self.step == Step::Up
    }

    /// The next packet for the adapter: `(true, command)` or `(false, ACL data)`. One command
    /// at a time, each answered before the next; data as the adapter has room.
    pub fn next_packet(&mut self) -> Option<(bool, Vec<u8>)> {
        if self.waiting.is_none() {
            if let Some(c) = self.commands.pop_front() {
                self.waiting = Some(hci::command_opcode(&c));
                self.waiting_since_ns = self.now_ns;
                return Some((true, c));
            }
        }
        if self.credits > 0 {
            if let Some(d) = self.data.pop_front() {
                self.credits -= 1;
                return Some((false, d));
            }
        }
        None
    }

    pub fn next_note(&mut self) -> Option<Note> {
        self.notes.pop_front()
    }

    /// Looks for controllers in pairing mode (and pairs the first it sees), or stops looking.
    /// Looking takes radio time from a controller already connected: only while asked.
    pub fn set_pairing(&mut self, on: bool) {
        self.pairing = on;
        self.settle();
    }

    /// Forgets a paired controller, and drops its link when it is connected.
    pub fn forget(&mut self, address: &Address) {
        let before = self.keys.0.len();
        self.keys.0.retain(|k| &k.address != address);
        if self.keys.0.len() != before {
            self.notes.push_back(Note::KeysChanged);
        }
        if let Some(l) = self.links.iter().find(|l| &l.address == address) {
            let mut p = l.handle.to_le_bytes().to_vec();
            p.push(0x13); // remote user terminated connection
            self.send(op::DISCONNECT, &p);
        }
    }

    /// Ends every link (the controllers switch off), as when the app quits.
    pub fn disconnect_all(&mut self) {
        let handles: Vec<u16> = self.links.iter().map(|l| l.handle).collect();
        for h in handles {
            let mut p = h.to_le_bytes().to_vec();
            p.push(0x15); // remote device terminated connection: power off
            self.send(op::DISCONNECT, &p);
        }
    }

    /// An output report (its id first) for a hand's controller. False when it isn't connected.
    pub fn send_output(&mut self, hand: Hand, report: &[u8]) -> bool {
        let Some(i) = self.ready_link(hand) else {
            return false;
        };
        let mut frame = vec![0xA2]; // HID DATA, output
        frame.extend_from_slice(report);
        let cid = self.links[i].interrupt.remote;
        self.l2cap(i, cid, &frame);
        true
    }

    /// Asks a hand's controller for a feature report; its answer comes as `Note::Feature`.
    pub fn get_feature(&mut self, hand: Hand, id: u8, size: u16) -> bool {
        let Some(i) = self.ready_link(hand) else {
            return false;
        };
        let size = size.to_le_bytes();
        // HID GET_REPORT, feature, with the buffer's size.
        let frame = [0x4B, id, size[0], size[1]];
        let cid = self.links[i].control.remote;
        self.l2cap(i, cid, &frame);
        true
    }

    /// Sets a feature report (its id first) on a hand's controller.
    pub fn set_feature(&mut self, hand: Hand, report: &[u8]) -> bool {
        let Some(i) = self.ready_link(hand) else {
            return false;
        };
        let mut frame = vec![0x53]; // HID SET_REPORT, feature
        frame.extend_from_slice(report);
        let cid = self.links[i].control.remote;
        self.l2cap(i, cid, &frame);
        true
    }

    /// The hands connected now.
    pub fn connected(&self) -> Vec<Hand> {
        self.links
            .iter()
            .filter(|l| l.announced)
            .filter_map(Link::hand)
            .collect()
    }

    fn ready_link(&self, hand: Hand) -> Option<usize> {
        self.links
            .iter()
            .position(|l| l.announced && l.hand() == Some(hand))
    }

    fn send(&mut self, opcode: u16, params: &[u8]) {
        self.commands.push_back(hci::command(opcode, params));
    }

    fn log(&mut self, text: impl Into<String>) {
        self.notes.push_back(Note::Log(text.into()));
    }

    fn fail(&mut self, why: impl Into<String>) {
        self.step = Step::Failed;
        self.commands.clear();
        self.notes.push_back(Note::Failed(why.into()));
    }

    // --- Time ---

    /// Call a few times a second: retries, and what a controller was given time to start.
    pub fn tick(&mut self, now_ns: i64) {
        self.now_ns = now_ns;
        if self.step == Step::Failed {
            return;
        }
        if let Some(opcode) = self.waiting {
            // The adapter answers a command at once; the reset after a firmware load takes longest.
            if self.waiting_since_ns == 0 {
                // Sent before the host was first told the time.
                self.waiting_since_ns = now_ns;
            }
            // The very first command may fall on an adapter still waking up (seen on the real
            // one: no answer to the first reset, the next start fine): it is sent again.
            if self.step == Step::Reset
                && self.reset_again < 3
                && now_ns - self.waiting_since_ns > 1_000_000_000
            {
                self.reset_again += 1;
                self.waiting = None;
                self.send(op::RESET, &[]);
                return;
            }
            if now_ns - self.waiting_since_ns > 5_000_000_000 {
                self.fail(format!("the adapter did not answer command {opcode:#06x}"));
                return;
            }
        }
        if self.step != Step::Up {
            return;
        }
        for i in 0..self.links.len() {
            self.advance(i);
        }
        self.settle();
    }

    /// What a link needs next, each thing once its turn has come.
    fn advance(&mut self, i: usize) {
        let now = self.now_ns;
        let l = &self.links[i];
        let (handle, address) = (l.handle, l.address);
        let waited = now - l.since_ns >= PATIENCE_NS || l.outgoing;

        // The lead of the link. Refused while the link is busy with something else: retried.
        if !l.central && l.encrypted && !l.role_asked && l.role_tries < TRIES && now >= l.role_at_ns
        {
            let mut p = address.to_vec();
            p.push(0x00); // become the central
            self.send(op::SWITCH_ROLE, &p);
            let l = &mut self.links[i];
            l.role_asked = true;
            l.role_tries += 1;
            return;
        }
        let l = &self.links[i];
        if l.central && !l.policy_set {
            // No role switch back, no hold, sniff or park: the link stays active.
            let mut p = handle.to_le_bytes().to_vec();
            p.extend_from_slice(&0u16.to_le_bytes());
            self.send(op::WRITE_LINK_POLICY_SETTINGS, &p);
            self.links[i].policy_set = true;
        }
        let l = &self.links[i];
        if !l.encrypted && !l.auth_asked && waited && l.auth_tries < TRIES && now >= l.auth_at_ns {
            self.send(op::AUTHENTICATION_REQUESTED, &handle.to_le_bytes());
            let l = &mut self.links[i];
            l.auth_asked = true;
            l.auth_tries += 1;
            return;
        }
        let l = &self.links[i];
        if !l.encrypted {
            return;
        }
        if l.name.is_none() && !l.name_asked {
            let mut p = address.to_vec();
            p.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]); // page scan repetition R1, no clock offset
            self.send(op::REMOTE_NAME_REQUEST, &p);
            self.links[i].name_asked = true;
        }
        // The channels: a controller that connected by itself opens them itself.
        let l = &self.links[i];
        let channels_due = l.outgoing || now - l.encrypted_at_ns >= PATIENCE_NS;
        if channels_due {
            if l.control.state == Channel::Closed {
                self.open_channel(i, PSM_CONTROL);
            } else if l.control.state == Channel::Open && l.interrupt.state == Channel::Closed {
                self.open_channel(i, PSM_INTERRUPT);
            }
        }
        let l = &self.links[i];
        if !l.announced
            && (l.central || l.role_tries >= TRIES)
            && l.control.state == Channel::Open
            && l.interrupt.state == Channel::Open
        {
            if let Some(hand) = l.hand() {
                // One controller a hand: a second one of the same hand is not taken.
                if self
                    .links
                    .iter()
                    .any(|o| o.announced && o.hand() == Some(hand))
                {
                    return;
                }
                self.links[i].announced = true;
                self.notes.push_back(Note::Connected { hand, address });
            }
        }
        // Polled often, asked last: nothing of a link's setup waits for it.
        let l = &self.links[i];
        if self.quick_poll && l.announced && l.central && !l.poll_asked && !l.poll_done {
            match POLL_LATENCIES_US.get(l.poll_rung) {
                Some(&latency) => {
                    let mut p = handle.to_le_bytes().to_vec();
                    p.push(0x00); // flags
                    p.push(0x02); // guaranteed: the latency is meant
                    p.extend_from_slice(&0u32.to_le_bytes()); // token rate: not said
                    p.extend_from_slice(&0u32.to_le_bytes()); // peak bandwidth: not said
                    p.extend_from_slice(&latency.to_le_bytes());
                    p.extend_from_slice(&u32::MAX.to_le_bytes()); // delay variation: any
                    self.send(op::QOS_SETUP, &p);
                    self.links[i].poll_asked = true;
                }
                None => self.links[i].poll_done = true,
            }
        }
    }

    /// The adapter's answer to a request to poll a link often: kept, or the next figure.
    fn poll_answered(&mut self, handle: Option<u16>, status: u8, latency_us: u32) {
        let Some(l) = self
            .links
            .iter_mut()
            .find(|l| l.poll_asked && handle.is_none_or(|h| h == l.handle))
        else {
            return;
        };
        l.poll_asked = false;
        if status == 0 {
            l.poll_done = true;
            self.log(format!(
                "a link is polled at least every {:.2} ms",
                f64::from(latency_us) / 1000.0
            ));
        } else {
            l.poll_rung += 1;
            self.log(format!(
                "the adapter refused a poll interval (status {status:#04x})"
            ));
        }
    }

    /// The adapter's listening and looking, as the links and `pairing` ask.
    fn settle(&mut self) {
        if self.step != Step::Up {
            return;
        }
        let full = self.links.len() >= 2;
        // Page scan while a controller may still connect; nothing while both are there.
        let scan = if full { 0 } else { 2 };
        if scan != self.scan {
            self.scan = scan;
            self.send(op::WRITE_SCAN_ENABLE, &[scan]);
        }
        let look = self.pairing && !full && self.paging.is_none();
        if look && !self.inquiring {
            self.inquiring = true;
            // The general inquiry code, 8 × 1.28 s, any number of answers.
            self.send(op::INQUIRY, &[0x33, 0x8B, 0x9E, 0x08, 0x00]);
        } else if !look && self.inquiring {
            self.inquiring = false;
            self.send(op::INQUIRY_CANCEL, &[]);
        }
    }

    // --- Events ---

    /// One whole HCI event from the adapter.
    pub fn event(&mut self, packet: &[u8], now_ns: i64) {
        self.now_ns = now_ns;
        let Some((code, p)) = hci::event(packet) else {
            return;
        };
        if self.step == Step::Failed {
            return;
        }
        match code {
            ev::COMMAND_COMPLETE if p.len() >= 3 => {
                let opcode = u16::from_le_bytes([p[1], p[2]]);
                if self.waiting == Some(opcode) {
                    self.waiting = None;
                }
                self.completed(opcode, &p[3..]);
            }
            ev::COMMAND_STATUS if p.len() >= 4 => {
                let opcode = u16::from_le_bytes([p[2], p[3]]);
                if self.waiting == Some(opcode) {
                    self.waiting = None;
                }
                if p[0] != 0 {
                    self.refused(opcode, p[0]);
                }
            }
            ev::NUMBER_OF_COMPLETED_PACKETS if !p.is_empty() => {
                for i in 0..p[0] as usize {
                    if let Some(n) = p.get(1 + 4 * i + 2..1 + 4 * i + 4) {
                        self.credits = self
                            .credits
                            .saturating_add(u16::from_le_bytes([n[0], n[1]]));
                    }
                }
            }
            ev::CONNECTION_REQUEST if p.len() >= 10 => {
                let address: Address = p[0..6].try_into().unwrap_or([0; 6]);
                // An ACL link from a controller we know, while there is room; anything else is refused.
                let known = self.keys.get(&address).is_some();
                if p[9] == 0x01 && known && self.links.len() < 2 {
                    let mut a = address.to_vec();
                    // The controller keeps the lead while the link is set up: asked to give it
                    // up at the accept, a paired controller hung up at once (reason 0x13, seen
                    // on the real ones at every reconnection). The lead is asked for once the
                    // link is encrypted (`advance`).
                    a.push(0x01);
                    self.send(op::ACCEPT_CONNECTION_REQUEST, &a);
                } else {
                    let mut a = address.to_vec();
                    a.push(0x0F); // unacceptable address
                    self.send(op::REJECT_CONNECTION_REQUEST, &a);
                }
            }
            ev::CONNECTION_COMPLETE if p.len() >= 11 => {
                let status = p[0];
                let handle = u16::from_le_bytes([p[1], p[2]]);
                let address: Address = p[3..9].try_into().unwrap_or([0; 6]);
                let outgoing = self.paging == Some(address);
                if outgoing {
                    self.paging = None;
                }
                self.log(format!(
                    "link {handle:#05x}: {} (status {status:#04x})",
                    if outgoing {
                        "made to a controller in pairing mode"
                    } else {
                        "a controller connected"
                    }
                ));
                if status != 0 {
                    self.log(format!(
                        "a controller's connection failed (status {status:#04x})"
                    ));
                } else if p[9] == 0x01 {
                    let known = self
                        .keys
                        .get(&address)
                        .map(|k| k.name.clone())
                        .filter(|n| !n.is_empty())
                        .or_else(|| {
                            self.heard
                                .iter()
                                .find(|h| h.0 == address)
                                .map(|h| h.1.clone())
                        });
                    // We lead a link we made. One a controller made we lead only when the
                    // switch asked for at the accept happened, which its event said just before.
                    let told = self.roles.iter().find(|r| r.0 == address).map(|r| r.1);
                    self.roles.retain(|r| r.0 != address);
                    let central = outgoing || told == Some(true);
                    self.links.push(Link {
                        handle,
                        address,
                        outgoing,
                        since_ns: now_ns,
                        central,
                        role_tries: 0,
                        role_at_ns: 0,
                        role_asked: false,
                        policy_set: false,
                        poll_rung: 0,
                        poll_asked: false,
                        poll_done: false,
                        encrypted: false,
                        auth_asked: false,
                        auth_at_ns: 0,
                        auth_tries: 0,
                        encrypted_at_ns: 0,
                        name: known,
                        name_asked: false,
                        control: Chan {
                            state: Channel::Closed,
                            local: CID_CONTROL,
                            remote: 0,
                        },
                        interrupt: Chan {
                            state: Channel::Closed,
                            local: CID_INTERRUPT,
                            remote: 0,
                        },
                        directory: Chan {
                            state: Channel::Closed,
                            local: CID_DIRECTORY,
                            remote: 0,
                        },
                        announced: false,
                        partial: Vec::new(),
                        next_id: 1,
                    });
                }
                self.settle();
            }
            ev::DISCONNECTION_COMPLETE if p.len() >= 4 => {
                let handle = u16::from_le_bytes([p[1], p[2]]);
                self.log(format!("link {handle:#05x}: ended (reason {:#04x})", p[3]));
                if let Some(i) = self.links.iter().position(|l| l.handle == handle) {
                    let l = self.links.remove(i);
                    if self.links.is_empty() {
                        // Packets that link still held are given back with it.
                        self.credits = self.acl_total;
                        self.data.clear();
                    }
                    if l.announced {
                        if let Some(hand) = l.hand() {
                            self.notes.push_back(Note::Disconnected { hand });
                        }
                    }
                }
                self.settle();
            }
            ev::QOS_SETUP_COMPLETE if p.len() >= 21 => {
                let handle = u16::from_le_bytes([p[1], p[2]]);
                let latency = u32::from_le_bytes([p[13], p[14], p[15], p[16]]);
                self.poll_answered(Some(handle), p[0], latency);
            }
            ev::ROLE_CHANGE if p.len() >= 8 => {
                let address: Address = p[1..7].try_into().unwrap_or([0; 6]);
                let now = self.now_ns;
                self.log(format!(
                    "a link's lead: {} (status {:#04x})",
                    if p[7] == 0 {
                        "the adapter"
                    } else {
                        "the controller"
                    },
                    p[0]
                ));
                if !self.links.iter().any(|l| l.address == address) {
                    self.roles.retain(|r| r.0 != address);
                    self.roles.push((address, p[0] == 0 && p[7] == 0x00));
                }
                if let Some(l) = self.links.iter_mut().find(|l| l.address == address) {
                    l.role_asked = false;
                    if p[0] == 0 {
                        l.central = p[7] == 0x00;
                    } else {
                        l.central = false;
                    }
                    if !l.central {
                        l.role_at_ns = now + RETRY_NS;
                        l.policy_set = false;
                        l.poll_asked = false;
                        l.poll_done = false;
                    }
                }
            }
            ev::LINK_KEY_REQUEST if p.len() >= 6 => {
                let address: Address = p[0..6].try_into().unwrap_or([0; 6]);
                match self.keys.get(&address) {
                    Some(k) => {
                        let mut a = address.to_vec();
                        a.extend_from_slice(&k.key);
                        self.send(op::LINK_KEY_REQUEST_REPLY, &a);
                    }
                    None => self.send(op::LINK_KEY_REQUEST_NEGATIVE_REPLY, &address),
                }
            }
            ev::PIN_CODE_REQUEST if p.len() >= 6 => {
                // A Sense controller pairs without a PIN; nothing else is paired here.
                self.send(op::PIN_CODE_REQUEST_NEGATIVE_REPLY, &p[0..6]);
            }
            ev::IO_CAPABILITY_REQUEST if p.len() >= 6 => {
                let mut a = p[0..6].to_vec();
                // No input, no output; no out-of-band data; bonding, no protection against a
                // person in the middle (there is nothing to compare numbers on).
                a.extend_from_slice(&[0x03, 0x00, 0x04]);
                self.send(op::IO_CAPABILITY_REQUEST_REPLY, &a);
            }
            ev::USER_CONFIRMATION_REQUEST if p.len() >= 6 => {
                self.send(op::USER_CONFIRMATION_REQUEST_REPLY, &p[0..6]);
            }
            ev::SIMPLE_PAIRING_COMPLETE if p.len() >= 7 && p[0] != 0 => {
                self.log(format!("pairing failed (status {:#04x})", p[0]));
            }
            ev::LINK_KEY_NOTIFICATION if p.len() >= 23 => {
                let address: Address = p[0..6].try_into().unwrap_or([0; 6]);
                let key: [u8; 16] = p[6..22].try_into().unwrap_or([0; 16]);
                let name = self
                    .links
                    .iter()
                    .find(|l| l.address == address)
                    .and_then(|l| l.name.clone())
                    .or_else(|| self.keys.get(&address).map(|k| k.name.clone()))
                    .unwrap_or_default();
                self.keys.put(Key {
                    address,
                    key,
                    kind: p[22],
                    name,
                });
                self.notes.push_back(Note::KeysChanged);
            }
            ev::AUTHENTICATION_COMPLETE if p.len() >= 3 => {
                let handle = u16::from_le_bytes([p[1], p[2]]);
                self.log(format!(
                    "link {handle:#05x}: authentication done (status {:#04x})",
                    p[0]
                ));
                let now = self.now_ns;
                if let Some(i) = self.links.iter().position(|l| l.handle == handle) {
                    if p[0] == 0 {
                        if !self.links[i].encrypted {
                            let mut a = handle.to_le_bytes().to_vec();
                            a.push(0x01);
                            self.send(op::SET_CONNECTION_ENCRYPTION, &a);
                        }
                    } else {
                        // A key the controller no longer has (it was paired elsewhere since):
                        // forgotten, so the next try pairs again.
                        let address = self.links[i].address;
                        if p[0] == 0x05 || p[0] == 0x06 {
                            let before = self.keys.0.len();
                            self.keys.0.retain(|k| k.address != address);
                            if self.keys.0.len() != before {
                                self.notes.push_back(Note::KeysChanged);
                            }
                        }
                        let l = &mut self.links[i];
                        l.auth_asked = false;
                        l.auth_at_ns = now + RETRY_NS;
                    }
                }
            }
            ev::ENCRYPTION_CHANGE if p.len() >= 4 => {
                let handle = u16::from_le_bytes([p[1], p[2]]);
                self.log(format!(
                    "link {handle:#05x}: encryption {} (status {:#04x})",
                    if p[3] != 0 { "on" } else { "off" },
                    p[0]
                ));
                let now = self.now_ns;
                if let Some(l) = self.links.iter_mut().find(|l| l.handle == handle) {
                    if p[0] == 0 && p[3] != 0 {
                        l.encrypted = true;
                        l.encrypted_at_ns = now;
                    }
                }
                // The channels the controller asked for meanwhile are answered now.
                if let Some(i) = self
                    .links
                    .iter()
                    .position(|l| l.handle == handle && l.encrypted)
                {
                    for control in [true, false] {
                        let l = &mut self.links[i];
                        let chan = if control {
                            &mut l.control
                        } else {
                            &mut l.interrupt
                        };
                        if let Channel::Held(id) = chan.state {
                            chan.state = Channel::Configuring {
                                ours: false,
                                theirs: false,
                            };
                            let source = chan.remote;
                            let mut r = chan.local.to_le_bytes().to_vec();
                            r.extend_from_slice(&source.to_le_bytes());
                            r.extend_from_slice(&[0, 0, 0, 0]); // success
                            self.signal(i, 0x03, id, &r);
                            self.configure(i, source);
                        }
                    }
                }
            }
            ev::REMOTE_NAME_REQUEST_COMPLETE if p.len() >= 7 => {
                let address: Address = p[1..7].try_into().unwrap_or([0; 6]);
                self.log(format!(
                    "a controller's name asked for (status {:#04x})",
                    p[0]
                ));
                if p[0] == 0 {
                    let raw = &p[7..];
                    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
                    let name = String::from_utf8_lossy(&raw[..end]).into_owned();
                    self.named(&address, name);
                } else if let Some(l) = self.links.iter_mut().find(|l| l.address == address) {
                    l.name_asked = false;
                }
            }
            ev::EXTENDED_INQUIRY_RESULT if p.len() >= 15 => {
                let address: Address = p[1..7].try_into().unwrap_or([0; 6]);
                let name = eir_name(&p[15..]);
                self.seen(address, p[7], name);
            }
            ev::INQUIRY_COMPLETE => {
                self.inquiring = false;
                self.settle();
            }
            _ => {}
        }
        if self.step == Step::Up {
            for i in 0..self.links.len() {
                self.advance(i);
            }
        }
    }

    /// A controller in pairing mode answered the inquiry.
    fn seen(&mut self, address: Address, repetition: u8, name: Option<String>) {
        let Some(name) = name else { return };
        if Hand::from_name(&name).is_none()
            || !self.pairing
            || self.paging.is_some()
            || self.links.len() >= 2
        {
            return;
        }
        if self.links.iter().any(|l| l.address == address) {
            return;
        }
        // Its old key, if any, is of no use: it is in pairing mode to get a new one.
        if self.keys.get(&address).is_some() {
            self.keys.0.retain(|k| k.address != address);
            self.notes.push_back(Note::KeysChanged);
        }
        self.heard.retain(|h| h.0 != address);
        self.heard.push((address, name));
        self.paging = Some(address);
        self.notes.push_back(Note::Pairing { address });
        if self.inquiring {
            self.inquiring = false;
            self.send(op::INQUIRY_CANCEL, &[]);
        }
        let mut p = address.to_vec();
        p.extend_from_slice(&0xCC18u16.to_le_bytes()); // every packet type
        p.extend_from_slice(&[repetition, 0x00, 0x00, 0x00, 0x00]); // no clock offset, no role switch
        self.send(op::CREATE_CONNECTION, &p);
    }

    fn named(&mut self, address: &Address, name: String) {
        if let Some(l) = self.links.iter_mut().find(|l| &l.address == address) {
            l.name = Some(name.clone());
        }
        if let Some(k) = self.keys.0.iter_mut().find(|k| &k.address == address) {
            if k.name != name {
                k.name = name;
                self.notes.push_back(Note::KeysChanged);
            }
        }
    }

    /// A command was refused (its status event).
    fn refused(&mut self, opcode: u16, status: u8) {
        let now = self.now_ns;
        self.log(format!(
            "command {opcode:#06x} refused (status {status:#04x})"
        ));
        match opcode {
            op::QOS_SETUP => self.poll_answered(None, status, 0),
            op::SWITCH_ROLE => {
                for l in self.links.iter_mut().filter(|l| l.role_asked) {
                    l.role_asked = false;
                    l.role_at_ns = now + RETRY_NS;
                }
            }
            op::AUTHENTICATION_REQUESTED => {
                for l in self
                    .links
                    .iter_mut()
                    .filter(|l| l.auth_asked && !l.encrypted)
                {
                    l.auth_asked = false;
                    l.auth_at_ns = now + RETRY_NS;
                }
            }
            op::CREATE_CONNECTION => {
                self.paging = None;
                self.log(format!(
                    "a controller could not be reached (status {status:#04x})"
                ));
                self.settle();
            }
            op::INQUIRY => {
                self.inquiring = false;
            }
            _ => {}
        }
    }

    /// A command was answered: the adapter's start, a step at a time.
    fn completed(&mut self, opcode: u16, ret: &[u8]) {
        let status = ret.first().copied().unwrap_or(0xFF);
        // (Opcode 0: the adapter saying it can take commands, not an answer.)
        if opcode == 0 || opcode == op::INQUIRY_CANCEL {
            return;
        }
        if self.step == Step::Up {
            return;
        }
        let bad = |what: &str| format!("the adapter refused to {what} (status {status:#04x})");
        match (self.step, opcode) {
            (Step::Reset, op::RESET) => {
                self.step = Step::Version;
                self.send(op::READ_LOCAL_VERSION, &[]);
            }
            (Step::Version, op::READ_LOCAL_VERSION) if ret.len() >= 9 => {
                let hci_version = ret[1];
                let hci_subversion = u16::from_le_bytes([ret[2], ret[3]]);
                let lmp_subversion = u16::from_le_bytes([ret[7], ret[8]]);
                if realtek::needs_firmware(hci_version, hci_subversion, lmp_subversion) {
                    if self.firmware.is_none() {
                        self.fail("the adapter needs its firmware, and Halliday's copy of it is missing");
                        return;
                    }
                    self.step = Step::RomVersion;
                    self.send(op::RTK_READ_ROM_VERSION, &[]);
                } else {
                    self.step = Step::Address;
                    self.send(op::READ_BD_ADDR, &[]);
                }
            }
            (Step::RomVersion, op::RTK_READ_ROM_VERSION) if ret.len() >= 2 && status == 0 => {
                let firmware = self.firmware.take().unwrap_or_default();
                match realtek::payload(&firmware, self.config.as_deref(), ret[1]) {
                    Ok(payload) => {
                        self.fragments = realtek::fragments(&payload);
                        self.step = Step::Download(0);
                        let first = self.fragments[0].clone();
                        self.send(op::RTK_DOWNLOAD, &first);
                    }
                    Err(e) => self.fail(format!("the adapter's firmware: {e}")),
                }
            }
            (Step::Download(i), op::RTK_DOWNLOAD) => {
                if status != 0 {
                    self.fail(bad("take its firmware"));
                } else if i + 1 < self.fragments.len() {
                    self.step = Step::Download(i + 1);
                    let next = self.fragments[i + 1].clone();
                    self.send(op::RTK_DOWNLOAD, &next);
                } else {
                    self.fragments.clear();
                    self.loaded = true;
                    self.step = Step::ResetLoaded;
                    self.send(op::RESET, &[]);
                }
            }
            (Step::ResetLoaded, op::RESET) => {
                self.step = Step::VersionLoaded;
                self.send(op::READ_LOCAL_VERSION, &[]);
            }
            (Step::VersionLoaded, op::READ_LOCAL_VERSION) => {
                self.step = Step::Address;
                self.send(op::READ_BD_ADDR, &[]);
            }
            (Step::Address, op::READ_BD_ADDR) if ret.len() >= 7 && status == 0 => {
                self.address = ret[1..7].try_into().unwrap_or([0; 6]);
                self.step = Step::Buffers;
                self.send(op::READ_BUFFER_SIZE, &[]);
            }
            (Step::Buffers, op::READ_BUFFER_SIZE) if ret.len() >= 8 && status == 0 => {
                self.acl_max = u16::from_le_bytes([ret[1], ret[2]]) as usize;
                self.credits = u16::from_le_bytes([ret[4], ret[5]]);
                self.acl_total = self.credits;
                self.step = Step::EventMask;
                // Every event of Bluetooth Classic, the pairing ones included.
                self.send(op::SET_EVENT_MASK, &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x3F]);
            }
            (Step::EventMask, op::SET_EVENT_MASK) => {
                self.step = Step::SimplePairing;
                self.send(op::WRITE_SIMPLE_PAIRING_MODE, &[0x01]);
            }
            (Step::SimplePairing, op::WRITE_SIMPLE_PAIRING_MODE) => {
                self.step = Step::InquiryMode;
                self.send(op::WRITE_INQUIRY_MODE, &[0x02]); // answers with the device's name
            }
            (Step::InquiryMode, op::WRITE_INQUIRY_MODE) => {
                self.step = Step::Class;
                self.send(op::WRITE_CLASS_OF_DEVICE, &[0x04, 0x01, 0x00]); // a computer
            }
            (Step::Class, op::WRITE_CLASS_OF_DEVICE) => {
                self.step = Step::Name;
                let mut name = [0u8; 248];
                name[..8].copy_from_slice(b"Halliday");
                self.send(op::WRITE_LOCAL_NAME, &name);
            }
            (Step::Name, op::WRITE_LOCAL_NAME) => {
                self.step = Step::LinkPolicy;
                // A new link may switch roles (ours to the lead); never sniff, hold or park.
                self.send(op::WRITE_DEFAULT_LINK_POLICY_SETTINGS, &[0x01, 0x00]);
            }
            (Step::LinkPolicy, op::WRITE_DEFAULT_LINK_POLICY_SETTINGS) => {
                self.step = Step::Scan;
                self.scan = 2;
                self.send(op::WRITE_SCAN_ENABLE, &[0x02]);
            }
            (Step::Scan, op::WRITE_SCAN_ENABLE) => {
                self.step = Step::Up;
                self.notes.push_back(Note::Ready { address: self.address, firmware: self.loaded });
                self.settle();
            }
            // An answer to something else (a reset's second answer, one left from before
            // Halliday took the adapter): not this step's.
            (step, _) if step.asks() != Some(opcode) => {}
            (step, _) => self.fail(format!("the adapter's start went wrong at {step:?} (command {opcode:#06x}, status {status:#04x})")),
        }
    }

    // --- L2CAP ---

    /// One whole ACL packet from the adapter.
    pub fn acl(&mut self, packet: &[u8], now_ns: i64) {
        self.now_ns = now_ns;
        let Some((handle, first, data)) = hci::parse_acl(packet) else {
            return;
        };
        let Some(i) = self.links.iter().position(|l| l.handle == handle) else {
            return;
        };
        let l = &mut self.links[i];
        if first {
            l.partial.clear();
        } else if l.partial.is_empty() {
            return; // the middle of a frame whose start was never seen
        }
        // The common case, a whole frame in one packet, without a copy into `partial`.
        let frame: Vec<u8>;
        let whole: &[u8] = if first
            && data.len() >= 4
            && data.len() == 4 + u16::from_le_bytes([data[0], data[1]]) as usize
        {
            data
        } else {
            l.partial.extend_from_slice(data);
            if l.partial.len() < 4
                || l.partial.len() < 4 + u16::from_le_bytes([l.partial[0], l.partial[1]]) as usize
            {
                return;
            }
            frame = std::mem::take(&mut l.partial);
            &frame
        };
        let cid = u16::from_le_bytes([whole[2], whole[3]]);
        let body = &whole[4..];
        if cid == CID_SIGNALING {
            self.signaling(i, body);
        } else if cid == self.links[i].interrupt.local {
            // HID DATA, input: the report follows.
            if body.first() == Some(&0xA1) && self.links[i].announced {
                if let Some(hand) = self.links[i].hand() {
                    self.notes.push_back(Note::Report {
                        hand,
                        bytes: body[1..].to_vec(),
                    });
                }
            }
        } else if cid == self.links[i].directory.local {
            if self.links[i].directory.state == Channel::Open {
                if let Some(answer) = directory_answer(body) {
                    let to = self.links[i].directory.remote;
                    self.l2cap(i, to, &answer);
                }
            }
        } else if cid == self.links[i].control.local {
            // HID DATA, feature: a GET_REPORT's answer.
            if body.first() == Some(&0xA3) {
                if let Some(hand) = self.links[i].hand() {
                    self.notes.push_back(Note::Feature {
                        hand,
                        bytes: body[1..].to_vec(),
                    });
                }
            }
        }
        if self.step == Step::Up && i < self.links.len() {
            self.advance(i);
        }
    }

    /// Queues an L2CAP frame on a link's channel, in as many ACL packets as it takes.
    fn l2cap(&mut self, i: usize, cid: u16, body: &[u8]) {
        let handle = self.links[i].handle;
        let mut frame = Vec::with_capacity(4 + body.len());
        frame.extend_from_slice(&(body.len() as u16).to_le_bytes());
        frame.extend_from_slice(&cid.to_le_bytes());
        frame.extend_from_slice(body);
        let max = self.acl_max.max(27);
        for (n, piece) in frame.chunks(max).enumerate() {
            self.data.push_back(hci::acl(handle, n == 0, piece));
        }
    }

    // (the directory's answers: `directory_answer`, below)

    fn signal(&mut self, i: usize, code: u8, id: u8, data: &[u8]) {
        let mut c = vec![code, id];
        c.extend_from_slice(&(data.len() as u16).to_le_bytes());
        c.extend_from_slice(data);
        self.l2cap(i, CID_SIGNALING, &c);
    }

    fn open_channel(&mut self, i: usize, psm: u16) {
        let l = &mut self.links[i];
        let id = l.next_id;
        l.next_id = if l.next_id == 255 { 1 } else { l.next_id + 1 };
        let chan = if psm == PSM_CONTROL {
            &mut l.control
        } else {
            &mut l.interrupt
        };
        chan.state = Channel::Asked(id);
        let local = chan.local;
        let mut d = psm.to_le_bytes().to_vec();
        d.extend_from_slice(&local.to_le_bytes());
        self.signal(i, 0x02, id, &d); // connection request
    }

    /// Our configuration request for a channel: nothing to ask, the defaults do.
    fn configure(&mut self, i: usize, remote: u16) {
        let l = &mut self.links[i];
        let id = l.next_id;
        l.next_id = if l.next_id == 255 { 1 } else { l.next_id + 1 };
        let mut d = remote.to_le_bytes().to_vec();
        d.extend_from_slice(&[0, 0]);
        self.signal(i, 0x04, id, &d);
    }

    /// The commands of one signaling frame.
    fn signaling(&mut self, i: usize, mut body: &[u8]) {
        while body.len() >= 4 {
            let (code, id) = (body[0], body[1]);
            let len = u16::from_le_bytes([body[2], body[3]]) as usize;
            if body.len() < 4 + len {
                return;
            }
            let d = &body[4..4 + len];
            body = &body[4 + len..];
            let u16_at = |n: usize| d.get(n..n + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
            match code {
                // Connection request: the controller opens a channel.
                0x02 => {
                    let (Some(psm), Some(source)) = (u16_at(0), u16_at(2)) else {
                        continue;
                    };
                    let l = &mut self.links[i];
                    // The directory is open to all, as everywhere: it holds no secret.
                    let encrypted = l.encrypted || psm == PSM_DIRECTORY;
                    let chan = match psm {
                        PSM_CONTROL => Some(&mut l.control),
                        PSM_INTERRUPT => Some(&mut l.interrupt),
                        PSM_DIRECTORY => Some(&mut l.directory),
                        _ => None,
                    };
                    // Refusals: no such service here (2), no room for a channel that is already
                    // there (4). Before the link is encrypted the controller is told to wait
                    // (a paired controller opens its channels the moment it connects, and
                    // hung up at once when refused: seen on the real ones).
                    let refusal = match &chan {
                        None => 0x02,
                        Some(c) if c.state != Channel::Closed => 0x04,
                        Some(_) => 0x00,
                    };
                    if refusal != 0 {
                        let line = format!(
                            "a channel asked for (service {psm:#06x}) was refused ({refusal})"
                        );
                        self.log(line);
                    }
                    let l = &mut self.links[i];
                    let chan = match psm {
                        PSM_CONTROL => Some(&mut l.control),
                        PSM_INTERRUPT => Some(&mut l.interrupt),
                        PSM_DIRECTORY => Some(&mut l.directory),
                        _ => None,
                    };
                    match chan {
                        Some(chan) if refusal == 0 && !encrypted => {
                            chan.remote = source;
                            chan.state = Channel::Held(id);
                            let mut r = chan.local.to_le_bytes().to_vec();
                            r.extend_from_slice(&source.to_le_bytes());
                            r.extend_from_slice(&[1, 0, 1, 0]); // pending: authentication
                            // And the authentication is asked for now, not after the wait.
                            l.since_ns -= PATIENCE_NS;
                            self.signal(i, 0x03, id, &r);
                            self.advance(i);
                        }
                        Some(chan) if refusal == 0 => {
                            chan.remote = source;
                            chan.state = Channel::Configuring {
                                ours: false,
                                theirs: false,
                            };
                            let mut r = chan.local.to_le_bytes().to_vec();
                            r.extend_from_slice(&source.to_le_bytes());
                            r.extend_from_slice(&[0, 0, 0, 0]); // success
                            self.signal(i, 0x03, id, &r);
                            self.configure(i, source);
                        }
                        _ => {
                            let mut r = vec![0, 0];
                            r.extend_from_slice(&source.to_le_bytes());
                            r.extend_from_slice(&[refusal, 0, 0, 0]);
                            self.signal(i, 0x03, id, &r);
                        }
                    }
                }
                // Connection response to a channel we asked for.
                0x03 => {
                    let (Some(dest), Some(source), Some(result)) =
                        (u16_at(0), u16_at(2), u16_at(4))
                    else {
                        continue;
                    };
                    let l = &mut self.links[i];
                    let chan = l.chan(source);
                    if chan.local != source || chan.state != Channel::Asked(id) {
                        continue;
                    }
                    match result {
                        0 => {
                            chan.remote = dest;
                            chan.state = Channel::Configuring {
                                ours: false,
                                theirs: false,
                            };
                            self.configure(i, dest);
                        }
                        1 => {} // pending: the answer comes
                        _ => chan.state = Channel::Closed,
                    }
                }
                // Configuration request: the controller's side of a channel. Accepted as it is.
                0x04 => {
                    let Some(dest) = u16_at(0) else { continue };
                    let l = &mut self.links[i];
                    let chan = l.chan(dest);
                    if chan.local != dest {
                        continue;
                    }
                    if let Channel::Configuring { ours, .. } = chan.state {
                        chan.state = if ours {
                            Channel::Open
                        } else {
                            Channel::Configuring { ours, theirs: true }
                        };
                    }
                    let mut r = chan.remote.to_le_bytes().to_vec();
                    r.extend_from_slice(&[0, 0, 0, 0]); // no flags, success
                    self.signal(i, 0x05, id, &r);
                }
                // Configuration response: ours was taken.
                0x05 => {
                    let (Some(source), Some(result)) = (u16_at(0), u16_at(4)) else {
                        continue;
                    };
                    let l = &mut self.links[i];
                    let chan = l.chan(source);
                    if chan.local != source || result != 0 {
                        continue;
                    }
                    if let Channel::Configuring { theirs, .. } = chan.state {
                        chan.state = if theirs {
                            Channel::Open
                        } else {
                            Channel::Configuring { ours: true, theirs }
                        };
                    }
                }
                // Disconnection request: the controller closes a channel.
                0x06 => {
                    let Some(dest) = u16_at(0) else { continue };
                    let l = &mut self.links[i];
                    let chan = l.chan(dest);
                    if chan.local == dest {
                        chan.state = Channel::Closed;
                    }
                    self.signal(i, 0x07, id, d);
                }
                // Echo request.
                0x08 => self.signal(i, 0x09, id, d),
                // Information request: nothing beyond the basics is supported.
                0x0A => {
                    let kind = u16_at(0).unwrap_or(0);
                    let mut r = kind.to_le_bytes().to_vec();
                    r.extend_from_slice(&[1, 0]); // not supported
                    self.signal(i, 0x0B, id, &r);
                }
                _ => {}
            }
        }
    }
}

/// The complete or shortened local name in an extended inquiry response.
fn eir_name(mut data: &[u8]) -> Option<String> {
    while data.len() >= 2 {
        let len = data[0] as usize;
        if len == 0 || data.len() < 1 + len {
            return None;
        }
        if data[1] == 0x09 || data[1] == 0x08 {
            return Some(String::from_utf8_lossy(&data[2..1 + len]).into_owned());
        }
        data = &data[1 + len..];
    }
    None
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;

impl Link {
    /// The channel with this id of ours (the interrupt one when none has it: callers check).
    fn chan(&mut self, local: u16) -> &mut Chan {
        if self.control.local == local {
            &mut self.control
        } else if self.directory.local == local {
            &mut self.directory
        } else {
            &mut self.interrupt
        }
    }
}

/// The answer to a question put to the service directory (SDP, Bluetooth Core Specification
/// Vol 3 Part B): Halliday lists no service, so a search finds nothing and a record asked for
/// by its handle does not exist.
fn directory_answer(question: &[u8]) -> Option<Vec<u8>> {
    let (&kind, rest) = question.split_first()?;
    let transaction = rest.get(0..2)?;
    let body: &[u8] = match kind {
        // Search: no record in total, none here, nothing more to come.
        0x02 => &[0, 0, 0, 0, 0],
        // Search with attributes: an empty list (two bytes), nothing more to come.
        0x06 => &[0, 2, 0x35, 0x00, 0],
        // A record's attributes: no such record.
        0x04 => &[0, 2],
        // Anything else: not understood.
        _ => &[0, 3],
    };
    let answer_kind = match kind {
        0x02 => 0x03,
        0x06 => 0x07,
        _ => 0x01,
    };
    let mut answer = vec![answer_kind, transaction[0], transaction[1]];
    answer.extend_from_slice(&(body.len() as u16).to_be_bytes());
    answer.extend_from_slice(body);
    Some(answer)
}
