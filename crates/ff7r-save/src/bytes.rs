//! Bounds-checked little-endian readers. Every access returns `None` instead of panicking.
#![allow(dead_code)] // some readers are used only by later modules

/// Returns `len` bytes starting at `off`, or `None` if out of range.
pub(crate) fn slice(b: &[u8], off: usize, len: usize) -> Option<&[u8]> {
    let end = off.checked_add(len)?;
    b.get(off..end)
}

fn array_at<const N: usize>(b: &[u8], off: usize) -> Option<[u8; N]> {
    slice(b, off, N)?.try_into().ok()
}

/// Reads a `u8` at `off`.
pub(crate) fn u8_at(b: &[u8], off: usize) -> Option<u8> {
    b.get(off).copied()
}

/// Reads a little-endian `u16` at `off`.
pub(crate) fn u16_at(b: &[u8], off: usize) -> Option<u16> {
    array_at(b, off).map(u16::from_le_bytes)
}

/// Reads a little-endian `u32` at `off`.
pub(crate) fn u32_at(b: &[u8], off: usize) -> Option<u32> {
    array_at(b, off).map(u32::from_le_bytes)
}

/// Reads a little-endian `i32` at `off`.
pub(crate) fn i32_at(b: &[u8], off: usize) -> Option<i32> {
    array_at(b, off).map(i32::from_le_bytes)
}

/// Reads a little-endian `u64` at `off`.
pub(crate) fn u64_at(b: &[u8], off: usize) -> Option<u64> {
    array_at(b, off).map(u64::from_le_bytes)
}

/// Reads a little-endian `f32` at `off`.
pub(crate) fn f32_at(b: &[u8], off: usize) -> Option<f32> {
    array_at(b, off).map(f32::from_le_bytes)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn reads_little_endian_values() {
        let b = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        assert_eq!(u8_at(&b, 0), Some(1));
        assert_eq!(u16_at(&b, 0), Some(0x0201));
        assert_eq!(u32_at(&b, 0), Some(0x0403_0201));
        assert_eq!(i32_at(&b, 4), Some(0x0807_0605));
        assert_eq!(u64_at(&b, 0), Some(0x0807_0605_0403_0201));
    }

    #[test]
    fn out_of_range_is_none() {
        let b = [0u8; 4];
        assert_eq!(u8_at(&b, 4), None);
        assert_eq!(u32_at(&b, 1), None);
        assert_eq!(u32_at(&b, usize::MAX), None);
        assert_eq!(slice(&b, 2, 3), None);
        assert_eq!(slice(&b, usize::MAX, 2), None);
        assert_eq!(slice(&b, 4, 0), Some(&b[..0]));
    }

    #[test]
    fn reads_f32() {
        let b = 1.5f32.to_le_bytes();
        assert_eq!(f32_at(&b, 0), Some(1.5));
    }
}
