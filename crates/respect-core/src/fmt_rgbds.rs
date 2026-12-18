use crate::ir::{BitOp, Cond, Inst, Op, Operand, Reg8, Reg16};

fn r8(r: Reg8) -> &'static str {
    match r {
        Reg8::B => "b",
        Reg8::C => "c",
        Reg8::D => "d",
        Reg8::E => "e",
        Reg8::H => "h",
        Reg8::L => "l",
        Reg8::A => "a",
        Reg8::Ixh => "ixh",
        Reg8::Ixl => "ixl",
        Reg8::Iyh => "iyh",
        Reg8::Iyl => "iyl",
        Reg8::I => "i",
        Reg8::R => "r",
        Reg8::Mb => "mb",
    }
}

fn r16(r: Reg16) -> &'static str {
    match r {
        Reg16::Bc => "bc",
        Reg16::De => "de",
        Reg16::Hl => "hl",
        Reg16::Sp => "sp",
        Reg16::Af => "af",
        Reg16::AfAlt => "af'",
        Reg16::Ix => "ix",
        Reg16::Iy => "iy",
    }
}

fn cc(c: Cond) -> &'static str {
    match c {
        Cond::Nz => "nz",
        Cond::Z => "z",
        Cond::Nc => "nc",
        Cond::C => "c",
        Cond::Po => "po",
        Cond::Pe => "pe",
        Cond::P => "p",
        Cond::M => "m",
    }
}

fn fmt_opnd(opnd: Operand, next_pc: u32) -> String {
    match opnd {
        Operand::Reg8(r) => r8(r).into(),
        Operand::Reg16(r) => r16(r).into(),
        Operand::Cond(c) => cc(c).into(),
        Operand::Bit(b) => format!("{b}"),
        Operand::Imm8(v) => format!("${v:02X}"),
        Operand::Imm16(v) => format!("${v:04X}"),
        Operand::ImmAddr(v) => format!("${v:04X}"),
        Operand::Rel(d) => format!("${:04X}", next_pc.wrapping_add(d as i32 as u32)),
        Operand::RstVec(v) => format!("${v:02X}"),
        Operand::MemInd(r) => format!("[{}]", r16(r)),
        Operand::MemIdx(ix, d) => {
            let name = match ix {
                crate::arch::IndexReg::Ix => "ix",
                crate::arch::IndexReg::Iy => "iy",
            };
            if d >= 0 {
                format!("[{name}+${d:02X}]")
            } else {
                format!("[{name}-${:02X}]", d.unsigned_abs())
            }
        }
        Operand::MemAddr(a) => format!("[${a:04X}]"),
        Operand::MemHighImm(n) => format!("[$FF00+${n:02X}]"),
        Operand::MemHighC => "[$FF00+c]".into(),
        Operand::IoImm(n) => format!("(${n:02X})"),
        Operand::IoC => "(c)".into(),
        Operand::HlInc => "[hli]".into(),
        Operand::HlDec => "[hld]".into(),
        Operand::SpDisp(d) => {
            if d >= 0 {
                format!("sp+${d:02X}")
            } else {
                format!("sp-${:02X}", d.unsigned_abs())
            }
        }
    }
}

pub fn fmt_rgbds(inst: &Inst) -> String {
    let next_pc = inst.pc.wrapping_add(inst.len as u32);
    let mnem = match inst.op {
        Op::Ld => "ld",
        Op::Ldh => "ldh",
        Op::Push => "push",
        Op::Pop => "pop",
        Op::Add => "add",
        Op::Adc => "adc",
        Op::Sub => "sub",
        Op::Sbc => "sbc",
        Op::And => "and",
        Op::Xor => "xor",
        Op::Or => "or",
        Op::Cp => "cp",
        Op::Inc => "inc",
        Op::Dec => "dec",
        Op::Daa => "daa",
        Op::Cpl => "cpl",
        Op::Ccf => "ccf",
        Op::Scf => "scf",
        Op::Rlca => "rlca",
        Op::Rrca => "rrca",
        Op::Rla => "rla",
        Op::Rra => "rra",
        Op::Rot(BitOp::Rlc) => "rlc",
        Op::Rot(BitOp::Rrc) => "rrc",
        Op::Rot(BitOp::Rl) => "rl",
        Op::Rot(BitOp::Rr) => "rr",
        Op::Rot(BitOp::Sla) => "sla",
        Op::Rot(BitOp::Sra) => "sra",
        Op::Rot(BitOp::Sll) => "sll",
        Op::Rot(BitOp::Srl) => "srl",
        Op::Rot(BitOp::Swap) => "swap",
        Op::Bit => "bit",
        Op::Res => "res",
        Op::Set => "set",
        Op::Jp => "jp",
        Op::Jr => "jr",
        Op::Call => "call",
        Op::Ret => "ret",
        Op::Reti => "reti",
        Op::Rst => "rst",
        Op::Nop => "nop",
        Op::Halt => "halt",
        Op::Stop => "stop",
        Op::Di => "di",
        Op::Ei => "ei",
        Op::Db | Op::Invalid => "db",
        Op::Dw => "dw",
        _ => return crate::fmt_zilog::fmt_zilog(inst),
    };
    let ops: Vec<String> = inst
        .ops
        .iter()
        .flatten()
        .map(|o| fmt_opnd(*o, next_pc))
        .collect();
    if ops.is_empty() {
        mnem.into()
    } else {
        format!("{mnem:<7} {}", ops.join(", "))
    }
}
