use crate::arch::{Cpu, DecodeCtx, IndexReg};
use crate::bits::{Cursor, oct_p, oct_q, oct_x, oct_y, oct_z};
use crate::dec_cb::{REG8_Z, idx_reg_hl};
use crate::ir::{Cond, Inst, Op, Operand, Reg8, Reg16};

pub(crate) const CC: [Cond; 8] = [
    Cond::Nz,
    Cond::Z,
    Cond::Nc,
    Cond::C,
    Cond::Po,
    Cond::Pe,
    Cond::P,
    Cond::M,
];

pub(crate) const ALU: [Op; 8] = [
    Op::Add,
    Op::Adc,
    Op::Sub,
    Op::Sbc,
    Op::And,
    Op::Xor,
    Op::Or,
    Op::Cp,
];

pub fn rp(p: u8, idx: Option<IndexReg>) -> Reg16 {
    match p {
        0 => Reg16::Bc,
        1 => Reg16::De,
        2 => match idx {
            Some(IndexReg::Ix) => Reg16::Ix,
            Some(IndexReg::Iy) => Reg16::Iy,
            None => Reg16::Hl,
        },
        _ => Reg16::Sp,
    }
}

pub fn rp2(p: u8, idx: Option<IndexReg>) -> Reg16 {
    if p == 3 { Reg16::Af } else { rp(p, idx) }
}

fn r8_op(cur: &mut Cursor, z: u8, idx: Option<IndexReg>, allow_ix_half: bool) -> Option<Operand> {
    match REG8_Z[z as usize] {
        Some(r) => {
            let reg = if allow_ix_half { idx_reg_hl(idx, r) } else { r };
            Some(Operand::Reg8(reg))
        }
        None => match idx {
            Some(ix) => Some(Operand::MemIdx(ix, cur.i8()?)),
            None => Some(Operand::MemInd(Reg16::Hl)),
        },
    }
}

pub fn decode_base(cur: &mut Cursor, off: usize, pc: u32, ctx: DecodeCtx, op: u8) -> Option<Inst> {
    let (x, y, z, p, q) = (oct_x(op), oct_y(op), oct_z(op), oct_p(op), oct_q(op));
    let w = ctx.imm_width();
    let idx = ctx.idx;

    let mut inst = match x {
        0 => {
            if ctx.cpu == Cpu::Sm83 {
                if let Some(res) = crate::dec_sm83::decode_sm83_x0(cur, off, pc, op) {
                    return res;
                }
            }
            match z {
                0 => match y {
                    0 => Inst::new(off, pc, cur.pos(), Op::Nop),
                    1 if ctx.cpu != Cpu::I8080 => Inst::new(off, pc, cur.pos(), Op::Ex)
                        .op2(Operand::Reg16(Reg16::Af), Operand::Reg16(Reg16::AfAlt)),
                    2 if ctx.cpu != Cpu::I8080 => {
                        let d = cur.i8()?;
                        Inst::new(off, pc, cur.pos(), Op::Djnz).op1(Operand::Rel(d))
                    }
                    3 if ctx.cpu != Cpu::I8080 => {
                        let d = cur.i8()?;
                        Inst::new(off, pc, cur.pos(), Op::Jr).op1(Operand::Rel(d))
                    }
                    4..=7 if ctx.cpu != Cpu::I8080 => {
                        let d = cur.i8()?;
                        Inst::new(off, pc, cur.pos(), Op::Jr)
                            .op2(Operand::Cond(CC[(y - 4) as usize]), Operand::Rel(d))
                    }
                    _ => Inst::new(off, pc, cur.pos(), Op::Invalid),
                },
                1 => {
                    let r = rp(p, idx);
                    if q == 0 {
                        let imm = cur.addr(w)?;
                        Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::Reg16(r), Operand::ImmAddr(imm))
                    } else {
                        let hl = rp(2, idx);
                        Inst::new(off, pc, cur.pos(), Op::Add)
                            .op2(Operand::Reg16(hl), Operand::Reg16(r))
                    }
                }
                2 => {
                    let hl = Operand::Reg16(rp(2, idx));
                    match (p, q) {
                        (0, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::MemInd(Reg16::Bc), Operand::Reg8(Reg8::A)),
                        (0, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::Reg8(Reg8::A), Operand::MemInd(Reg16::Bc)),
                        (1, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::MemInd(Reg16::De), Operand::Reg8(Reg8::A)),
                        (1, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::Reg8(Reg8::A), Operand::MemInd(Reg16::De)),
                        (2, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::MemAddr(cur.addr(w)?), hl),
                        (2, 1) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(hl, Operand::MemAddr(cur.addr(w)?)),
                        (3, 0) => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::MemAddr(cur.addr(w)?), Operand::Reg8(Reg8::A)),
                        _ => Inst::new(off, pc, cur.pos(), Op::Ld)
                            .op2(Operand::Reg8(Reg8::A), Operand::MemAddr(cur.addr(w)?)),
                    }
                }
                3 => {
                    let op_kind = if q == 0 { Op::Inc } else { Op::Dec };
                    Inst::new(off, pc, cur.pos(), op_kind).op1(Operand::Reg16(rp(p, idx)))
                }
                4 | 5 => {
                    let op_kind = if z == 4 { Op::Inc } else { Op::Dec };
                    let dst = r8_op(cur, y, idx, true)?;
                    Inst::new(off, pc, cur.pos(), op_kind).op1(dst)
                }
                6 => {
                    let dst = r8_op(cur, y, idx, true)?;
                    let imm = cur.u8()?;
                    Inst::new(off, pc, cur.pos(), Op::Ld).op2(dst, Operand::Imm8(imm))
                }
                _ => {
                    const MISC0: [Op; 8] = [
                        Op::Rlca,
                        Op::Rrca,
                        Op::Rla,
                        Op::Rra,
                        Op::Daa,
                        Op::Cpl,
                        Op::Scf,
                        Op::Ccf,
                    ];
                    Inst::new(off, pc, cur.pos(), MISC0[y as usize])
                }
            }
        }
        1 => {
            if y == 6 && z == 6 {
                Inst::new(off, pc, cur.pos(), Op::Halt)
            } else {
                // On Z80 DD/FD: if either operand is (IX+d), the other cannot use IXH/IXL
                let allow_half = y != 6 && z != 6;
                let dst = r8_op(cur, y, idx, allow_half)?;
                let src = r8_op(cur, z, idx, allow_half)?;
                Inst::new(off, pc, cur.pos(), Op::Ld).op2(dst, src)
            }
        }
        2 => {
            let src = r8_op(cur, z, idx, true)?;
            let alu = ALU[y as usize];
            if matches!(alu, Op::Add | Op::Adc | Op::Sbc) {
                Inst::new(off, pc, cur.pos(), alu).op2(Operand::Reg8(Reg8::A), src)
            } else {
                Inst::new(off, pc, cur.pos(), alu).op1(src)
            }
        }
        _ => {
            if ctx.cpu == Cpu::Sm83 {
                return crate::dec_sm83::decode_sm83_x3(cur, off, pc, ctx, op);
            }
            match z {
                0 => Inst::new(off, pc, cur.pos(), Op::Ret).op1(Operand::Cond(CC[y as usize])),
                1 => {
                    if q == 0 {
                        Inst::new(off, pc, cur.pos(), Op::Pop).op1(Operand::Reg16(rp2(p, idx)))
                    } else {
                        match p {
                            0 => Inst::new(off, pc, cur.pos(), Op::Ret),
                            1 if ctx.cpu != Cpu::I8080 => Inst::new(off, pc, cur.pos(), Op::Exx),
                            2 => Inst::new(off, pc, cur.pos(), Op::Jp)
                                .op1(Operand::MemInd(rp(2, idx))),
                            3 => Inst::new(off, pc, cur.pos(), Op::Ld)
                                .op2(Operand::Reg16(Reg16::Sp), Operand::Reg16(rp(2, idx))),
                            _ => Inst::new(off, pc, cur.pos(), Op::Invalid),
                        }
                    }
                }
                2 => Inst::new(off, pc, cur.pos(), Op::Jp).op2(
                    Operand::Cond(CC[y as usize]),
                    Operand::ImmAddr(cur.addr(w)?),
                ),
                3 => match y {
                    0 => Inst::new(off, pc, cur.pos(), Op::Jp).op1(Operand::ImmAddr(cur.addr(w)?)),
                    2 => Inst::new(off, pc, cur.pos(), Op::Out)
                        .op2(Operand::IoImm(cur.u8()?), Operand::Reg8(Reg8::A)),
                    3 => Inst::new(off, pc, cur.pos(), Op::In)
                        .op2(Operand::Reg8(Reg8::A), Operand::IoImm(cur.u8()?)),
                    4 => Inst::new(off, pc, cur.pos(), Op::Ex)
                        .op2(Operand::MemInd(Reg16::Sp), Operand::Reg16(rp(2, idx))),
                    5 => Inst::new(off, pc, cur.pos(), Op::Ex)
                        .op2(Operand::Reg16(Reg16::De), Operand::Reg16(Reg16::Hl)),
                    6 => Inst::new(off, pc, cur.pos(), Op::Di),
                    7 => Inst::new(off, pc, cur.pos(), Op::Ei),
                    _ => Inst::new(off, pc, cur.pos(), Op::Invalid), // 0xCB handled before decode_base
                },
                4 => Inst::new(off, pc, cur.pos(), Op::Call).op2(
                    Operand::Cond(CC[y as usize]),
                    Operand::ImmAddr(cur.addr(w)?),
                ),
                5 => {
                    if q == 0 {
                        Inst::new(off, pc, cur.pos(), Op::Push).op1(Operand::Reg16(rp2(p, idx)))
                    } else if p == 0 {
                        Inst::new(off, pc, cur.pos(), Op::Call).op1(Operand::ImmAddr(cur.addr(w)?))
                    } else {
                        Inst::new(off, pc, cur.pos(), Op::Invalid) // 0xDD/0xED/0xFD handled upstream
                    }
                }
                6 => {
                    let imm = Operand::Imm8(cur.u8()?);
                    let alu = ALU[y as usize];
                    if matches!(alu, Op::Add | Op::Adc | Op::Sbc) {
                        Inst::new(off, pc, cur.pos(), alu).op2(Operand::Reg8(Reg8::A), imm)
                    } else {
                        Inst::new(off, pc, cur.pos(), alu).op1(imm)
                    }
                }
                _ => Inst::new(off, pc, cur.pos(), Op::Rst).op1(Operand::RstVec(y * 8)),
            }
        }
    };
    inst.suffix = ctx.suffix;
    Some(inst)
}
