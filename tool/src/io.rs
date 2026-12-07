use crate::util::align_to;

use std::io::{Result, Write};

pub(crate) struct Writer<'a, W: Write> {
    w: &'a mut W,
    offset: usize,
    len: usize,
}

impl<'a, W: Write> Writer<'a, W> {
    pub fn new(w: &'a mut W) -> Self {
        Self::with_offset(w, 0)
    }

    pub fn with_offset(w: &'a mut W, offset: usize) -> Self {
        Self { w, offset, len: 0 }
    }

    /// Returns bytes written
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub fn offset(&self) -> usize {
        self.offset + self.len
    }

    #[inline(always)]
    pub fn write_all(&mut self, array: &[u8]) -> Result<()> {
        self.w.write_all(array)?;
        self.len += array.len();
        Ok(())
    }

    #[inline(always)]
    pub fn write_u32(&mut self, val: u32) -> Result<()> {
        self.write_all(&val.to_le_bytes())
    }

    #[inline(always)]
    pub fn write_u64(&mut self, val: u64) -> Result<()> {
        self.write_all(&val.to_le_bytes())
    }

    /// Writes zero-terminated C-style string.
    #[inline(always)]
    pub fn write_cstring(&mut self, s: &str) -> Result<()> {
        self.write_all(s.as_bytes())?;
        self.write_all(&[0])
    }

    pub fn align<const ALIGNMENT: usize>(&mut self) -> Result<()> {
        let padding = align_to::<ALIGNMENT>(self.offset()) - self.offset();
        self.write_all(&[0; ALIGNMENT][..padding])
    }

    /// Like `align`, for an alignment only known at runtime.
    pub fn align_to(&mut self, alignment: usize) -> Result<()> {
        let padding = self.offset().next_multiple_of(alignment) - self.offset();
        self.write_all(&vec![0; padding])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_pads_relative_to_offset() {
        let mut out = Vec::new();
        let mut writer = Writer::with_offset(&mut out, 3);
        writer.write_all(&[1, 2]).unwrap(); // absolute offset 5
        writer.align::<4>().unwrap();
        assert_eq!(writer.offset(), 8);
        assert_eq!(writer.len(), 5);
        assert_eq!(out, [1, 2, 0, 0, 0]);
    }

    #[test]
    fn align_to_pads_relative_to_offset() {
        let mut out = Vec::new();
        let mut writer = Writer::with_offset(&mut out, 3);
        writer.write_all(&[1, 2]).unwrap(); // absolute offset 5
        writer.align_to(16).unwrap();
        assert_eq!(writer.offset(), 16);
        assert_eq!(out.len(), 13);
    }

    #[test]
    fn write_u64_is_little_endian() {
        let mut out = Vec::new();
        Writer::new(&mut out).write_u64(0x0102030405060708).unwrap();
        assert_eq!(out, [8, 7, 6, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn align_does_not_pad_aligned_data() {
        let mut out = Vec::new();
        let mut writer = Writer::new(&mut out);
        writer.write_u32(7).unwrap();
        writer.align::<4>().unwrap();
        assert_eq!(out.len(), 4);
    }
}
