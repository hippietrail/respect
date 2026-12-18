use crate::arch::{Ez80Suffix, IndexReg};
use crate::ir::{BitOp, Cond, Inst, IntMode, Op, Operand, Reg8, Reg16};

fn r8(r: Reg8) -> &'static str {
    match r {
        Reg8::B => "B",
        Reg8::C => "C",
        Reg8::D => "D",
        Reg8::E => "E",
        Reg8::H => "H",
        Reg8::L => "L",
        Reg8::A => "A",
        Reg8::Ixh => "IXH",
        Reg8::Ixl => "IXL",
        Reg8::Iyh => "IYH",
        Reg8::Iyl => "IYL",
        Reg8::I => "I",
        Reg8::R => "R",
        Reg8::Mb => "MB",
    }
}

fn r16(r: Reg16) -> &'static str {
    match r {
        Reg16::Bc => "BC",
        Reg16::De => "DE",
        Reg16::Hl => "HL",
        Reg16::Sp => "SP",
        Reg16::Af => "AF",
        Reg16::AfAlt => "AF'",
        Reg16::Ix => "IX",
        Reg16::Iy => "IY",
    }
}

fn cc(c: Cond) -> &'static str {
    match c {
        Cond::Nz => "NZ",
        Cond::Z => "Z",
        Cond::Nc => "NC",
        Cond::C => "C",
        Cond::Po => "PO",
        Cond::Pe => "PE",
        Cond::P => "P",
        Cond::M => "M",
    }
}

fn bit_op(b: BitOp) -> &'static str {
    match b {
        BitOp::Rlc => "RLC",
        BitOp::Rrc => "RRC",
        BitOp::Rl => "RL",
        BitOp::Rr => "RR",
        BitOp::Sla => "SLA",
        BitOp::Sra => "SRA",
        BitOp::Sll => "SLL",
        BitOp::Srl => "SRL",
        BitOp::Swap => "SWAP",
    }
}

fn fmt_opnd(opnd: Operand, next_pc: u32) -> String {
    match opnd {
        Operand::Reg8(r) => r8(r).into(),
        Operand::Reg16(r) => r16(r).into(),
        Operand::Cond(c) => cc(c).into(),
        Operand::Bit(b) => format!("{b}"),
        Operand::Imm8(v) => format!("{v:02X}h"),
        Operand::Imm16(v) => format!("{v:04X}h"),
        Operand::ImmAddr(v) => format!("{v:04X}h"),
        Operand::Rel(d) => {
            let target = next_pc.wrapping_add(d as i32 as u32);
            format!("{target:04X}h")
        }
        Operand::RstVec(v) => format!("{v:02X}h"),
        Operand::MemInd(r) => format!("({})", r16(r)),
        Operand::MemIdx(ix, d) => {
            let name = match ix {
                IndexReg::Ix => "IX",
                IndexReg::Iy => "IY",
            };
            if d >= 0 {
                format!("({name}+{d:02X}h)")
            } else {
                format!("({name}-{:02X}h)", d.unsigned_abs())
            }
        }
        Operand::MemAddr(a) => format!("({a:04X}h)"),
        Operand::MemHighImm(n) => format!("(FF00h+{n:02X}h)"),
        Operand::MemHighC => "(FF00h+C)".into(),
        Operand::IoImm(n) => format!("({n:02X}h)"),
        Operand::IoC => "(C)".into(),
        Operand::HlInc => "(HL+)".into(),
        Operand::HlDec => "(HL-)".into(),
        Operand::SpDisp(d) => {
            if d >= 0 {
                format!("SP+{d:02X}h")
            } else {
                format!("SP-{:02X}h", d.unsigned_abs())
            }
        }
    }
}

fn suffix_str(s: Option<Ez80Suffix>) -> &'static str {
    match s {
        Some(Ez80Suffix::Sis) => ".SIS",
        Some(Ez80Suffix::Lis) => ".LIS",
        Some(Ez80Suffix::Sil) => ".SIL",
        Some(Ez80Suffix::Lil) => ".LIL",
        None => "",
    }
}

pub fn fmt_zilog(inst: &Inst) -> String {
    let next_pc = inst.pc.wrapping_add(inst.len as u32);
    let mut mnem = match inst.op {
        Op::Ld => "LD",
        Op::Ldh => "LDH",
        Op::Ldi => "LDI",
        Op::Ldir => "LDIR",
        Op::Ldd => "LDD",
        Op::Lddr => "LDDR",
        Op::Push => "PUSH",
        Op::Pop => "POP",
        Op::Ex => "EX",
        Op::Exx => "EXX",
        Op::Add => "ADD",
        Op::Adc => "ADC",
        Op::Sub => "SUB",
        Op::Sbc => "SBC",
        Op::And => "AND",
        Op::Xor => "XOR",
        Op::Or => "OR",
        Op::Cp => "CP",
        Op::Inc => "INC",
        Op::Dec => "DEC",
        Op::Daa => "DAA",
        Op::Cpl => "CPL",
        Op::Neg => "NEG",
        Op::Ccf => "CCF",
        Op::Scf => "SCF",
        Op::Rlca => "RLCA",
        Op::Rrca => "RRCA",
        Op::Rla => "RLA",
        Op::Rra => "RRA",
        Op::Rld => "RLD",
        Op::Rrd => "RRD",
        Op::Rot(b) => bit_op(b),
        Op::Bit => "BIT",
        Op::Res => "RES",
        Op::Set => "SET",
        Op::Jp => "JP",
        Op::Jr => "JR",
        Op::Djnz => "DJNZ",
        Op::Call => "CALL",
        Op::Ret => "RET",
        Op::Reti => "RETI",
        Op::Retn => "RETN",
        Op::Rst => "RST",
        Op::In => "IN",
        Op::Ini => "INI",
        Op::Inir => "INIR",
        Op::Ind => "IND",
        Op::Indr => "INDR",
        Op::Out => "OUT",
        Op::Outi => "OUTI",
        Op::Otir => "OTIR",
        Op::Outd => "OUTD",
        Op::Otdr => "OTDR",
        Op::Cpi => "CPI",
        Op::Cpir => "CPIR",
        Op::Cpd => "CPD",
        Op::Cpdr => "CPDR",
        Op::Nop => "NOP",
        Op::Halt => "HALT",
        Op::Stop => "STOP",
        Op::Di => "DI",
        Op::Ei => "EI",
        Op::Im(IntMode::Im0) => "IM 0",
        Op::Im(IntMode::Im1) => "IM 1",
        Op::Im(IntMode::Im2) => "IM 2",
        Op::Im(IntMode::Im01) => "IM 0/1",
        Op::Db => "DB",
        Op::Dw => "DW",
        Op::Invalid => "DB",
    }
    .to_string();

    mnem.push_str(suffix_str(inst.suffix));

    let ops: Vec<String> = inst
        .ops
        .iter()
        .flatten()
        .map(|o| fmt_opnd(*o, next_pc))
        .collect();
    if ops.is_empty() {
        mnem
    } else {
        format!("{mnem:<7} {}", ops.join(", "))
    }
}
