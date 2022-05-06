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

    /// Writes zero-terminated C-style string.
    #[inline(always)]
    pub fn write_cstring(&mut self, s: &str) -> Result<()> {
        self.write_all(&s.as_bytes())?;
        self.write_all(&[0])
    }

    pub fn align<const ALIGNMENT: usize>(&mut self) -> Result<()> {
        let padded_len = align_to::<ALIGNMENT>(self.offset());
        while self.len() < padded_len {
            self.write_all(&[0])?
        }
        Ok(())
    }
}
