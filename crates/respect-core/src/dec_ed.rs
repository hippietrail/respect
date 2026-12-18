use crate::arch::DecodeCtx;
use crate::bits::{Cursor, oct_p, oct_q, oct_x, oct_y, oct_z};
use crate::dec_base::rp;
use crate::dec_cb::REG8_Z;
use crate::ir::{Inst, IntMode, Op, Operand, Reg8, Reg16};

const IM_TABLE: [IntMode; 8] = [
    IntMode::Im0,
    IntMode::Im01,
    IntMode::Im1,
    IntMode::Im2,
    IntMode::Im0,
    IntMode::Im01,
    IntMode::Im1,
    IntMode::Im2,
];

const BLOCK_OPS: [[Op; 4]; 4] = [
    [Op::Ldi, Op::Cpi, Op::Ini, Op::Outi],
    [Op::Ldd, Op::Cpd, Op::Ind, Op::Outd],
    [Op::Ldir, Op::Cpir, Op::Inir, Op::Otir],
    [Op::Lddr, Op::Cpdr, Op::Indr, Op::Otdr],
];

pub fn decode_ed(cur: &mut Cursor, off: usize, pc: u32, ctx: DecodeCtx) -> Option<Inst> {
    let op = cur.u8()?;
    let (x, y, z, p, q) = (oct_x(op), oct_y(op), oct_z(op), oct_p(op), oct_q(op));
    let w = ctx.imm_width();

    let mut inst = match x {
        1 => match z {
            0 => match REG8_Z[y as usize] {
                Some(r) => {
                    Inst::new(off, pc, cur.pos(), Op::In).op2(Operand::Reg8(r), Operand::IoC)
                }
                None => Inst::new(off, pc, cur.pos(), Op::In).op1(Operand::IoC), // undocumented IN (C)
            },
            1 => match REG8_Z[y as usize] {
                Some(r) => {
                    Inst::new(off, pc, cur.pos(), Op::Out).op2(Operand::IoC, Operand::Reg8(r))
                }
                None => Inst::new(off, pc, cur.pos(), Op::Out).op2(Operand::IoC, Operand::Imm8(0)),
            },
            2 => {
                let op_kind = if q == 0 { Op::Sbc } else { Op::Adc };
                Inst::new(off, pc, cur.pos(), op_kind)
                    .op2(Operand::Reg16(Reg16::Hl), Operand::Reg16(rp(p, None)))
            }
            3 => {
                let addr = Operand::MemAddr(cur.addr(w)?);
                let reg = Operand::Reg16(rp(p, None));
                if q == 0 {
                    Inst::new(off, pc, cur.pos(), Op::Ld).op2(addr, reg)
                } else {
                    Inst::new(off, pc, cur.pos(), Op::Ld).op2(reg, addr)
                }
            }
            4 => Inst::new(off, pc, cur.pos(), Op::Neg),
            5 => {
                let ret_op = if y == 1 { Op::Reti } else { Op::Retn };
                Inst::new(off, pc, cur.pos(), ret_op)
            }
            6 => Inst::new(off, pc, cur.pos(), Op::Im(IM_TABLE[y as usize])),
            _ => match y {
                0 => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::I), Operand::Reg8(Reg8::A)),
                1 => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::R), Operand::Reg8(Reg8::A)),
                2 => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::Reg8(Reg8::I)),
                3 => Inst::new(off, pc, cur.pos(), Op::Ld)
                    .op2(Operand::Reg8(Reg8::A), Operand::Reg8(Reg8::R)),
                4 => Inst::new(off, pc, cur.pos(), Op::Rrd),
                5 => Inst::new(off, pc, cur.pos(), Op::Rld),
                _ => Inst::new(off, pc, cur.pos(), Op::Nop),
            },
        },
        2 if y >= 4 && z <= 3 => {
            let bop = BLOCK_OPS[(y - 4) as usize][z as usize];
            Inst::new(off, pc, cur.pos(), bop)
        }
        _ => Inst::new(off, pc, cur.pos(), Op::Invalid),
    };
    inst.suffix = ctx.suffix;
    Some(inst)
}
