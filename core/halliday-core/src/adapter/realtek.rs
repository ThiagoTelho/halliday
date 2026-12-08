//! The firmware a Realtek RTL8761B adapter needs loaded at every start: it comes up running
//! its ROM, and the patch for that ROM is sent in pieces through a vendor command.
//!
//! The file's layout ("Realtech" epatch) and the procedure follow Google's Bumble
//! (`bumble/drivers/rtk.py`, Apache-2.0). The firmware itself is Realtek's, redistributable
//! (linux-firmware's `LICENCE.rtlwifi_firmware.txt`): fetched at build time, never committed.

use thiserror::Error;

/// The longest piece one download command carries.
pub const FRAGMENT: usize = 252;
const SIGNATURE: &[u8] = b"Realtech";
const EXTENSION: [u8; 4] = [0x51, 0x04, 0xFD, 0x77];

/// The LMP subversion an RTL8761B's ROM reports before its firmware is loaded.
pub const ROM_8761: u16 = 0x8761;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FirmwareError {
    #[error("not a Realtek firmware file")]
    NotFirmware,
    #[error("the firmware file is cut short")]
    Short,
    #[error("the firmware file holds no patch for this adapter's ROM (version {0})")]
    NoPatch(u8),
}

/// Whether an adapter reporting these versions is an RTL8761B still running its ROM, the
/// firmware not yet loaded. (After loading, the LMP subversion is the firmware's own.)
pub fn needs_firmware(hci_version: u8, hci_subversion: u16, lmp_subversion: u16) -> bool {
    lmp_subversion == ROM_8761
        && hci_subversion == 0x000B
        && (hci_version == 0x0A || hci_version == 0x00)
}

/// What to send an adapter whose ROM is version `rom_version`: that ROM's patch from the
/// firmware file, the file's version in its last four bytes, then the configuration file's
/// bytes when there is one.
pub fn payload(
    firmware: &[u8],
    config: Option<&[u8]>,
    rom_version: u8,
) -> Result<Vec<u8>, FirmwareError> {
    if !firmware.starts_with(SIGNATURE) || !firmware.ends_with(&EXTENSION) {
        return Err(FirmwareError::NotFirmware);
    }
    if firmware.len() < 14 {
        return Err(FirmwareError::Short);
    }
    let version = &firmware[8..12];
    let patches = u16::from_le_bytes([firmware[12], firmware[13]]) as usize;
    if 14 + 8 * patches > firmware.len() {
        return Err(FirmwareError::Short);
    }
    // Three tables, one entry a patch: chip ids (16 bits), lengths (16 bits), offsets (32 bits).
    let u16_at = |i: usize| u16::from_le_bytes([firmware[i], firmware[i + 1]]) as usize;
    let u32_at = |i: usize| {
        u32::from_le_bytes([
            firmware[i],
            firmware[i + 1],
            firmware[i + 2],
            firmware[i + 3],
        ]) as usize
    };
    for i in 0..patches {
        let chip = u16_at(14 + 2 * i);
        if chip != rom_version as usize + 1 {
            continue;
        }
        let length = u16_at(14 + 2 * patches + 2 * i);
        let offset = u32_at(14 + 4 * patches + 4 * i);
        if length < 4 || offset + length > firmware.len() {
            return Err(FirmwareError::Short);
        }
        let mut out = firmware[offset..offset + length - 4].to_vec();
        out.extend_from_slice(version);
        if let Some(config) = config {
            out.extend_from_slice(config);
        }
        return Ok(out);
    }
    Err(FirmwareError::NoPatch(rom_version))
}

/// The download commands' parameters for a payload, in order: an index byte (the piece's
/// number in seven bits, the top bit set on the last piece), then at most `FRAGMENT` bytes.
pub fn fragments(payload: &[u8]) -> Vec<Vec<u8>> {
    let count = payload.len().div_ceil(FRAGMENT).max(1);
    (0..count)
        .map(|i| {
            let mut index = (i & 0x7F) as u8;
            if i == count - 1 {
                index |= 0x80;
            }
            let piece = &payload
                [(i * FRAGMENT).min(payload.len())..((i + 1) * FRAGMENT).min(payload.len())];
            let mut p = Vec::with_capacity(1 + piece.len());
            p.push(index);
            p.extend_from_slice(piece);
            p
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A firmware file of the real layout with two patches, for ROM versions 0 and 1.
    fn file() -> Vec<u8> {
        let a: Vec<u8> = (0..10).collect(); // last 4 bytes are replaced by the version
        let b: Vec<u8> = (100..120).collect();
        let mut f = SIGNATURE.to_vec();
        f.extend_from_slice(&0xAABBCCDDu32.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes()); // chip ids: ROM version + 1
        f.extend_from_slice(&2u16.to_le_bytes());
        f.extend_from_slice(&(a.len() as u16).to_le_bytes());
        f.extend_from_slice(&(b.len() as u16).to_le_bytes());
        let first = 14 + 8 * 2;
        f.extend_from_slice(&(first as u32).to_le_bytes());
        f.extend_from_slice(&((first + a.len()) as u32).to_le_bytes());
        f.extend_from_slice(&a);
        f.extend_from_slice(&b);
        f.extend_from_slice(&EXTENSION);
        f
    }

    #[test]
    fn the_patch_for_the_adapters_rom_is_taken_with_the_files_version_at_its_end() {
        let p = payload(&file(), None, 1).unwrap();
        assert_eq!(p.len(), 20);
        assert_eq!(&p[..16], &(100..116).collect::<Vec<u8>>()[..]);
        assert_eq!(&p[16..], &0xAABBCCDDu32.to_le_bytes());
        let with_config = payload(&file(), Some(&[9, 9]), 0).unwrap();
        assert_eq!(with_config.len(), 12);
        assert_eq!(&with_config[10..], &[9, 9]);
    }

    #[test]
    fn a_file_that_is_not_firmware_or_has_no_patch_is_refused() {
        assert_eq!(
            payload(b"something else", None, 0),
            Err(FirmwareError::NotFirmware)
        );
        assert_eq!(payload(&file(), None, 5), Err(FirmwareError::NoPatch(5)));
        let mut cut = file();
        let at = cut.len() - 10;
        cut.drain(at..at + 6); // still signed at both ends, a patch's bytes gone
        assert_eq!(payload(&cut, None, 1), Err(FirmwareError::Short));
    }

    #[test]
    fn pieces_are_numbered_and_the_last_one_marked() {
        let pieces = fragments(&vec![7u8; FRAGMENT * 2 + 5]);
        assert_eq!(pieces.len(), 3);
        assert_eq!((pieces[0][0], pieces[0].len()), (0x00, 1 + FRAGMENT));
        assert_eq!((pieces[1][0], pieces[1].len()), (0x01, 1 + FRAGMENT));
        assert_eq!((pieces[2][0], pieces[2].len()), (0x82, 6));
        // The index wraps in seven bits.
        let many = fragments(&vec![0u8; FRAGMENT * 130]);
        assert_eq!(many[128][0], 0x00);
        assert_eq!(many[129][0], 0x81);
    }

    #[test]
    fn only_an_rtl8761b_on_its_rom_asks_for_firmware() {
        assert!(needs_firmware(0x0A, 0x000B, 0x8761));
        assert!(!needs_firmware(0x0A, 0xDFC6, 0xD922)); // the same adapter, firmware loaded
        assert!(!needs_firmware(0x06, 0x1000, 0x220E)); // another maker's
    }
}
