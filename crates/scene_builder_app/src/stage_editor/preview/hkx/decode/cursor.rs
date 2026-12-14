//! Little-endian reads over a byte slice, with block-relative alignment.

pub(super) struct Cursor<'a> {
    pub(super) buf: &'a [u8],
    pub(super) base: usize,
    pub(super) pos: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).ok_or("spline data overflow")?;
        let s = self.buf.get(self.pos..end).ok_or("spline data truncated")?;
        self.pos = end;
        Ok(s)
    }
    pub(super) fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    pub(super) fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    pub(super) fn f32(&mut self) -> Result<f32, String> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    /// Align relative to the start of the block.
    pub(super) fn align(&mut self, to: usize) {
        let rel = self.pos - self.base;
        self.pos += (to - rel % to) % to;
    }
}
