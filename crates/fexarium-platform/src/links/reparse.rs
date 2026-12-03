//! The bytes of a mount point (`REPARSE_DATA_BUFFER`), built and read as plain data.

use windows::Win32::System::SystemServices::IO_REPARSE_TAG_MOUNT_POINT;

/// The prefix of a path in the language of the kernel.
const KERNEL: [u16; 4] = [b'\\' as u16, b'?' as u16, b'?' as u16, b'\\' as u16];
/// Tag, length of the data, reserved, and the four fields that place the two names.
const HEADER: usize = 16;

/// The buffer that makes a folder lead to `target`, given in UTF-16.
pub fn mount_point(target: &[u16]) -> Option<Vec<u8>> {
    let substitute: Vec<u16> = KERNEL.iter().chain(target).copied().collect();
    let (sub, shown) = (substitute.len() * 2, target.len() * 2);
    let names: Vec<u8> = substitute
        .iter()
        .chain(&[0])
        .chain(target)
        .chain(&[0])
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let mut buffer = IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes().to_vec();
    for field in [8 + names.len(), 0, 0, sub, sub + 2, shown] {
        buffer.extend_from_slice(&u16::try_from(field).ok()?.to_le_bytes());
    }
    buffer.extend(names);
    Some(buffer)
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*data.get(at)?, *data.get(at + 1)?]))
}

/// The target of a mount point, without the prefix of the kernel. `None` for another
/// kind of reparse point or for data that does not hold together.
pub fn target_of(data: &[u8]) -> Option<Vec<u16>> {
    let tag = data.get(..4)?;
    if tag != IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes() {
        return None;
    }
    let offset = usize::from(u16_at(data, 8)?);
    let length = usize::from(u16_at(data, 10)?);
    let name = data.get(HEADER + offset..HEADER + offset + length)?;
    let units: Vec<u16> = name
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    Some(units.strip_prefix(&KERNEL).unwrap_or(&units).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_built_is_read_back_and_damaged_data_is_refused() {
        let target: Vec<u16> = r"C:\a b\ñ".encode_utf16().collect();
        let data = mount_point(&target).unwrap();
        assert_eq!(target_of(&data), Some(target));
        assert_eq!(target_of(&data[..20]), None);
        assert_eq!(target_of(&[0u8; 32]), None);
        assert_eq!(mount_point(&vec![65; 40_000]), None);
    }
}
