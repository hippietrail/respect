pub mod arch;
pub mod bits;
pub mod dec_base;
pub mod dec_cb;
pub mod dec_ed;
pub mod dec_idx;
pub mod dec_sm83;
pub mod dialect;
pub mod fmt_intel;
pub mod fmt_rgbds;
pub mod fmt_zilog;
pub mod format;
pub mod ir;
pub mod map;

use arch::{Cpu, DecodeCtx, Syntax};
use dec_idx::decode_one;
use ir::{Inst, Op, Operand};
use map::{MemMap, RegionKind};

pub fn decode_at(buf: &[u8], off: usize, map: &MemMap, cpu: Cpu, adl: bool) -> Inst {
    let Some(reg) = map.find(off) else {
        return Inst::new(off, off as u32, 1, Op::Db);
    };
    let pc = reg.pc_at(off);
    let slice = &buf[off..reg.end.min(buf.len())];
    if slice.is_empty() {
        return Inst::new(off, pc, 0, Op::Invalid);
    }

    match reg.kind {
        RegionKind::DataBytes => Inst::new(off, pc, 1, Op::Db).op1(Operand::Imm8(slice[0])),
        RegionKind::DataWords => {
            if slice.len() >= 2 {
                let w = u16::from_le_bytes([slice[0], slice[1]]);
                Inst::new(off, pc, 2, Op::Dw).op1(Operand::Imm16(w))
            } else {
                Inst::new(off, pc, 1, Op::Db).op1(Operand::Imm8(slice[0]))
            }
        }
        RegionKind::Code => {
            let eff_adl = reg.adl.unwrap_or(adl);
            let ctx = DecodeCtx::new(cpu, eff_adl);
            decode_one(slice, off, pc, ctx)
        }
    }
}

pub fn format_inst(inst: &Inst, syntax: Syntax) -> String {
    match syntax {
        Syntax::Zilog => fmt_zilog::fmt_zilog(inst),
        Syntax::Intel => fmt_intel::fmt_intel(inst),
        Syntax::Rgbds => fmt_rgbds::fmt_rgbds(inst),
    }
}
