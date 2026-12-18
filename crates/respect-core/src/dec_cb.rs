use crate::arch::{Cpu, DecodeCtx, IndexReg};
use crate::bits::{Cursor, oct_x, oct_y, oct_z};
use crate::ir::{BitOp, Inst, Op, Operand, Reg8};

pub const REG8_Z: [Option<Reg8>; 8] = [
    Some(Reg8::B),
    Some(Reg8::C),
    Some(Reg8::D),
    Some(Reg8::E),
    Some(Reg8::H),
    Some(Reg8::L),
    None, // (HL) or (IX+d)
    Some(Reg8::A),
];

const BIT_OPS: [BitOp; 8] = [
    BitOp::Rlc,
    BitOp::Rrc,
    BitOp::Rl,
    BitOp::Rr,
    BitOp::Sla,
    BitOp::Sra,
    BitOp::Sll,
    BitOp::Srl,
];

pub fn decode_cb(cur: &mut Cursor, off: usize, pc: u32, ctx: DecodeCtx, disp: Option<i8>) -> Inst {
    let Some(op) = cur.u8() else {
        return Inst::new(off, pc, cur.pos(), Op::Invalid);
    };
    let len = cur.pos();
    let (x, y, z) = (oct_x(op), oct_y(op), oct_z(op));

    let target = match (ctx.idx, disp, REG8_Z[z as usize]) {
        (Some(ix), Some(d), _) => Operand::MemIdx(ix, d),
        (_, _, Some(r)) => Operand::Reg8(r),
        (_, _, None) => Operand::MemInd(crate::ir::Reg16::Hl),
    };

    // Undocumented Z80 DDCB/FDCB: result is also copied into register `z` when z != 6
    let copy_reg = match (ctx.idx, REG8_Z[z as usize]) {
        (Some(_), Some(r)) => Some(Operand::Reg8(r)),
        _ => None,
    };

    let mut inst = match x {
        0 => {
            let bop = if y == 6 && ctx.cpu == Cpu::Lr35902 {
                BitOp::Swap
            } else {
                BIT_OPS[y as usize]
            };
            match copy_reg {
                Some(dst) => Inst::new(off, pc, len, Op::Rot(bop)).op2(dst, target),
                None => Inst::new(off, pc, len, Op::Rot(bop)).op1(target),
            }
        }
        1 => Inst::new(off, pc, len, Op::Bit).op2(Operand::Bit(y), target),
        2 => match copy_reg {
            Some(dst) => Inst::new(off, pc, len, Op::Res).op3(dst, Operand::Bit(y), target),
            None => Inst::new(off, pc, len, Op::Res).op2(Operand::Bit(y), target),
        },
        _ => match copy_reg {
            Some(dst) => Inst::new(off, pc, len, Op::Set).op3(dst, Operand::Bit(y), target),
            None => Inst::new(off, pc, len, Op::Set).op2(Operand::Bit(y), target),
        },
    };
    inst.suffix = ctx.suffix;
    inst
}

#[allow(dead_code)]
pub fn idx_reg_hl(idx: Option<IndexReg>, r: Reg8) -> Reg8 {
    match (idx, r) {
        (Some(IndexReg::Ix), Reg8::H) => Reg8::Ixh,
        (Some(IndexReg::Ix), Reg8::L) => Reg8::Ixl,
        (Some(IndexReg::Iy), Reg8::H) => Reg8::Iyh,
        (Some(IndexReg::Iy), Reg8::L) => Reg8::Iyl,
        _ => r,
    }
}
