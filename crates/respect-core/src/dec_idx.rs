use crate::arch::{DecodeCtx, IndexReg};
use crate::bits::Cursor;
use crate::dec_base::decode_base;
use crate::dec_cb::decode_cb;
use crate::dec_ed::decode_ed;
use crate::ir::{Inst, Op};

pub fn decode_indexed(
    cur: &mut Cursor,
    off: usize,
    pc: u32,
    mut ctx: DecodeCtx,
    ix: IndexReg,
) -> Option<Inst> {
    ctx.idx = Some(ix);
    loop {
        let op = cur.u8()?;
        match op {
            0xDD => ctx.idx = Some(IndexReg::Ix),
            0xFD => ctx.idx = Some(IndexReg::Iy),
            0xED => {
                ctx.idx = None;
                return decode_ed(cur, off, pc, ctx);
            }
            0xCB => {
                let disp = cur.i8()?;
                return Some(decode_cb(cur, off, pc, ctx, Some(disp)));
            }
            _ => return decode_base(cur, off, pc, ctx, op),
        }
    }
}

pub fn decode_one(buf: &[u8], off: usize, pc: u32, mut ctx: DecodeCtx) -> Inst {
    let mut cur = Cursor::new(buf);
    let Some(first) = cur.u8() else {
        return Inst::new(off, pc, 0, Op::Invalid);
    };

    // eZ80 .SIS / .LIS / .SIL / .LIL prefix bytes (0x40, 0x49, 0x52, 0x5B)
    let op = if ctx.cpu == crate::arch::Cpu::Ez80 {
        use crate::arch::Ez80Suffix::*;
        let suf = match first {
            0x40 => Some(Sis),
            0x49 => Some(Lis),
            0x52 => Some(Sil),
            0x5B => Some(Lil),
            _ => None,
        };
        if suf.is_some() {
            ctx.suffix = suf;
            match cur.u8() {
                Some(next) => next,
                None => return Inst::new(off, pc, cur.pos(), Op::Invalid),
            }
        } else {
            first
        }
    } else {
        first
    };

    let res = match op {
        0xCB if ctx.cpu.has_cb() => Some(decode_cb(&mut cur, off, pc, ctx, None)),
        0xED if ctx.cpu.has_ed() => decode_ed(&mut cur, off, pc, ctx),
        0xDD if ctx.cpu.has_idx() => decode_indexed(&mut cur, off, pc, ctx, IndexReg::Ix),
        0xFD if ctx.cpu.has_idx() => decode_indexed(&mut cur, off, pc, ctx, IndexReg::Iy),
        _ => decode_base(&mut cur, off, pc, ctx, op),
    };

    res.unwrap_or_else(|| Inst::new(off, pc, cur.pos(), Op::Invalid))
}
