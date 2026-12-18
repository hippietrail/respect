use crate::{
    arch::DecodeCtx,
    bits::{Cursor, oct_p, oct_q, oct_y, oct_z},
    dec_base::{ALU, CC, rp2},
    ir::{Inst, Op, Operand, Reg8, Reg16},
};

pub fn decode_sm83_x0(cur: &mut Cursor, off: usize, pc: u32, op: u8) -> Option<Option<Inst>> {
    let (y, z, p, q) = (oct_y(op), oct_z(op), oct_p(op), oct_q(op));
    let inst =
        match (z, y) {
            (0, 1) => {
                let addr = cur.u16()? as u32;
                Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::MemAddr(addr), Operand::Reg16(Reg16::Sp))
            }
            (0, 2) => Inst::new(off, pc, cur.pos(), Op::Stop),
            (2, _) => match (p, q) {
                (0, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::MemInd(Reg16::Bc), Operand::Reg8(Reg8::A)),
                (0, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::MemInd(Reg16::Bc)),
                (1, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::MemInd(Reg16::De), Operand::Reg8(Reg8::A)),
                (1, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::MemInd(Reg16::De)),
                (2, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::HlInc, Operand::Reg8(Reg8::A)),
                (2, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::HlInc),
                (3, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::HlDec, Operand::Reg8(Reg8::A)),
                _ => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::HlDec),
            },
            _ => return None,
        };
    Some(Some(inst))
}

pub fn decode_sm83_x3(
    cur: &mut Cursor,
    off: usize,
    pc: u32,
    ctx: DecodeCtx,
    op: u8,
) -> Option<Inst> {
    let (y, z, p) = (oct_y(op), oct_z(op), oct_p(op));
    let w = ctx.imm_width();
    let inst =
        match op {
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                Inst::new(off, pc, cur.pos(), Op::Ret).op1(Operand::Cond(CC[y as usize]))
            }
            0xC2 | 0xCA | 0xD2 | 0xDA => Inst::new(off, pc, cur.pos(), Op::Jp).op2(
                Operand::Cond(CC[y as usize]),
                Operand::ImmAddr(cur.addr(w)?),
            ),
            0xC4 | 0xCC | 0xD4 | 0xDC => Inst::new(off, pc, cur.pos(), Op::Call).op2(
                Operand::Cond(CC[y as usize]),
                Operand::ImmAddr(cur.addr(w)?),
            ),
            0xC1 | 0xD1 | 0xE1 | 0xF1 => {
                Inst::new(off, pc, cur.pos(), Op::Pop).op1(Operand::Reg16(rp2(p, None)))
            }
            0xC5 | 0xD5 | 0xE5 | 0xF5 => {
                Inst::new(off, pc, cur.pos(), Op::Push).op1(Operand::Reg16(rp2(p, None)))
            }
            0xC9 => Inst::new(off, pc, cur.pos(), Op::Ret),
            0xD9 => Inst::new(off, pc, cur.pos(), Op::Reti),
            0xE9 => Inst::new(off, pc, cur.pos(), Op::Jp).op1(Operand::MemInd(Reg16::Hl)),
            0xF9 => Inst::new(off, pc, cur.pos(), Op::Ld)
                .op2(Operand::Reg16(Reg16::Sp), Operand::Reg16(Reg16::Hl)),
            0xC3 => Inst::new(off, pc, cur.pos(), Op::Jp).op1(Operand::ImmAddr(cur.addr(w)?)),
            0xF3 => Inst::new(off, pc, cur.pos(), Op::Di),
            0xFB => Inst::new(off, pc, cur.pos(), Op::Ei),
            0xCD => Inst::new(off, pc, cur.pos(), Op::Call).op1(Operand::ImmAddr(cur.addr(w)?)),
            0xE0 => Inst::new(off, pc, cur.pos(), Op::Ldh)
                .op2(Operand::MemHighImm(cur.u8()?), Operand::Reg8(Reg8::A)),
            0xF0 => Inst::new(off, pc, cur.pos(), Op::Ldh)
                .op2(Operand::Reg8(Reg8::A), Operand::MemHighImm(cur.u8()?)),
            0xE2 => Inst::new(off, pc, cur.pos(), Op::Ldh)
                .op2(Operand::MemHighC, Operand::Reg8(Reg8::A)),
            0xF2 => Inst::new(off, pc, cur.pos(), Op::Ldh)
                .op2(Operand::Reg8(Reg8::A), Operand::MemHighC),
            0xEA => Inst::new(off, pc, cur.pos(), Op::Ld)
                .op2(Operand::MemAddr(cur.addr(w)?), Operand::Reg8(Reg8::A)),
            0xFA => Inst::new(off, pc, cur.pos(), Op::Ld)
                .op2(Operand::Reg8(Reg8::A), Operand::MemAddr(cur.addr(w)?)),
            0xE8 => Inst::new(off, pc, cur.pos(), Op::Add)
                .op2(Operand::Reg16(Reg16::Sp), Operand::SpDisp(cur.i8()?)),
            0xF8 => Inst::new(off, pc, cur.pos(), Op::Ld)
                .op2(Operand::Reg16(Reg16::Hl), Operand::SpDisp(cur.i8()?)),
            _ if z == 6 => {
                let imm = Operand::Imm8(cur.u8()?);
                let alu = ALU[y as usize];
                if matches!(alu, Op::Add | Op::Adc | Op::Sbc) {
                    Inst::new(off, pc, cur.pos(), alu).op2(Operand::Reg8(Reg8::A), imm)
                } else {
                    Inst::new(off, pc, cur.pos(), alu).op1(imm)
                }
            }
            _ if z == 7 => Inst::new(off, pc, cur.pos(), Op::Rst).op1(Operand::RstVec(y * 8)),
            _ => Inst::new(off, pc, cur.pos(), Op::Invalid),
        };
    Some(inst)
}
