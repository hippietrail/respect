#[inline]
pub fn oct_x(op: u8) -> u8 {
    op >> 6
}

#[inline]
pub fn oct_y(op: u8) -> u8 {
    (op >> 3) & 0x07
}

#[inline]
pub fn oct_z(op: u8) -> u8 {
    op & 0x07
}

#[inline]
pub fn oct_p(op: u8) -> u8 {
    (op >> 4) & 0x03
}

#[inline]
pub fn oct_q(op: u8) -> u8 {
    (op >> 3) & 0x01
}

pub struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    pub fn pos(&self) -> usize {
        self.pos
    }

    #[inline]
    pub fn u8(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    #[inline]
    pub fn i8(&mut self) -> Option<i8> {
        self.u8().map(|b| b as i8)
    }

    #[inline]
    pub fn u16(&mut self) -> Option<u16> {
        let lo = self.u8()? as u16;
        let hi = self.u8()? as u16;
        Some(lo | (hi << 8))
    }

    #[inline]
    pub fn u24(&mut self) -> Option<u32> {
        let b0 = self.u8()? as u32;
        let b1 = self.u8()? as u32;
        let b2 = self.u8()? as u32;
        Some(b0 | (b1 << 8) | (b2 << 16))
    }

    #[inline]
    pub fn addr(&mut self, width: usize) -> Option<u32> {
        match width {
            3 => self.u24(),
            _ => self.u16().map(|v| v as u32),
        }
    }
}
