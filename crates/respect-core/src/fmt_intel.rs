use crate::fmt_zilog::fmt_zilog;
use crate::ir::{Cond, Inst, Op, Operand, Reg8, Reg16};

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

fn rp(r: Reg16) -> &'static str {
    match r {
        Reg16::Bc => "B",
        Reg16::De => "D",
        Reg16::Hl => "H",
        Reg16::Sp => "SP",
        Reg16::Af => "PSW",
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

fn opnd8(o: Operand) -> Option<&'static str> {
    match o {
        Operand::Reg8(r) => Some(r8(r)),
        Operand::MemInd(Reg16::Hl) => Some("M"),
        _ => None,
    }
}

pub fn fmt_intel(inst: &Inst) -> String {
    let a = inst.ops[0];
    let b = inst.ops[1];

    match (inst.op, a, b) {
        (Op::Nop, _, _) => "NOP".into(),
        (Op::Halt, _, _) => "HLT".into(),
        (Op::Di, _, _) => "DI".into(),
        (Op::Ei, _, _) => "EI".into(),
        (Op::Rlca, _, _) => "RLC".into(),
        (Op::Rrca, _, _) => "RRC".into(),
        (Op::Rla, _, _) => "RAL".into(),
        (Op::Rra, _, _) => "RAR".into(),
        (Op::Daa, _, _) => "DAA".into(),
        (Op::Cpl, _, _) => "CMA".into(),
        (Op::Scf, _, _) => "STC".into(),
        (Op::Ccf, _, _) => "CMC".into(),

        // Loads
        (Op::Ld, Some(dst), Some(src)) if opnd8(dst).is_some() && opnd8(src).is_some() => {
            format!("MOV     {}, {}", opnd8(dst).unwrap(), opnd8(src).unwrap())
        }
        (Op::Ld, Some(dst), Some(Operand::Imm8(n))) if opnd8(dst).is_some() => {
            format!("MVI     {}, {n:02X}H", opnd8(dst).unwrap())
        }
        (Op::Ld, Some(Operand::Reg16(r)), Some(Operand::ImmAddr(nn)))
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp) =>
        {
            format!("LXI     {}, {nn:04X}H", rp(r))
        }
        (Op::Ld, Some(Operand::MemInd(r)), Some(Operand::Reg8(Reg8::A)))
            if matches!(r, Reg16::Bc | Reg16::De) =>
        {
            format!("STAX    {}", rp(r))
        }
        (Op::Ld, Some(Operand::Reg8(Reg8::A)), Some(Operand::MemInd(r)))
            if matches!(r, Reg16::Bc | Reg16::De) =>
        {
            format!("LDAX    {}", rp(r))
        }
        (Op::Ld, Some(Operand::MemAddr(nn)), Some(Operand::Reg16(Reg16::Hl))) => {
            format!("SHLD    {nn:04X}H")
        }
        (Op::Ld, Some(Operand::Reg16(Reg16::Hl)), Some(Operand::MemAddr(nn))) => {
            format!("LHLD    {nn:04X}H")
        }
        (Op::Ld, Some(Operand::MemAddr(nn)), Some(Operand::Reg8(Reg8::A))) => {
            format!("STA     {nn:04X}H")
        }
        (Op::Ld, Some(Operand::Reg8(Reg8::A)), Some(Operand::MemAddr(nn))) => {
            format!("LDA     {nn:04X}H")
        }
        (Op::Ld, Some(Operand::Reg16(Reg16::Sp)), Some(Operand::Reg16(Reg16::Hl))) => "SPHL".into(),

        // 16-bit & 8-bit Inc/Dec/Add
        (Op::Inc, Some(Operand::Reg16(r)), None)
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp) =>
        {
            format!("INX     {}", rp(r))
        }
        (Op::Dec, Some(Operand::Reg16(r)), None)
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp) =>
        {
            format!("DCX     {}", rp(r))
        }
        (Op::Add, Some(Operand::Reg16(Reg16::Hl)), Some(Operand::Reg16(r)))
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp) =>
        {
            format!("DAD     {}", rp(r))
        }
        (Op::Inc, Some(dst), None) if opnd8(dst).is_some() => {
            format!("INR     {}", opnd8(dst).unwrap())
        }
        (Op::Dec, Some(dst), None) if opnd8(dst).is_some() => {
            format!("DCR     {}", opnd8(dst).unwrap())
        }

        // ALU
        (Op::Add, Some(Operand::Reg8(Reg8::A)), Some(src)) if opnd8(src).is_some() => {
            format!("ADD     {}", opnd8(src).unwrap())
        }
        (Op::Adc, Some(Operand::Reg8(Reg8::A)), Some(src)) if opnd8(src).is_some() => {
            format!("ADC     {}", opnd8(src).unwrap())
        }
        (Op::Sub, Some(src), None) if opnd8(src).is_some() => {
            format!("SUB     {}", opnd8(src).unwrap())
        }
        (Op::Sbc, Some(Operand::Reg8(Reg8::A)), Some(src)) if opnd8(src).is_some() => {
            format!("SBB     {}", opnd8(src).unwrap())
        }
        (Op::And, Some(src), None) if opnd8(src).is_some() => {
            format!("ANA     {}", opnd8(src).unwrap())
        }
        (Op::Xor, Some(src), None) if opnd8(src).is_some() => {
            format!("XRA     {}", opnd8(src).unwrap())
        }
        (Op::Or, Some(src), None) if opnd8(src).is_some() => {
            format!("ORA     {}", opnd8(src).unwrap())
        }
        (Op::Cp, Some(src), None) if opnd8(src).is_some() => {
            format!("CMP     {}", opnd8(src).unwrap())
        }

        (Op::Add, Some(Operand::Reg8(Reg8::A)), Some(Operand::Imm8(n))) => {
            format!("ADI     {n:02X}H")
        }
        (Op::Adc, Some(Operand::Reg8(Reg8::A)), Some(Operand::Imm8(n))) => {
            format!("ACI     {n:02X}H")
        }
        (Op::Sub, Some(Operand::Imm8(n)), None) => format!("SUI     {n:02X}H"),
        (Op::Sbc, Some(Operand::Reg8(Reg8::A)), Some(Operand::Imm8(n))) => {
            format!("SBI     {n:02X}H")
        }
        (Op::And, Some(Operand::Imm8(n)), None) => format!("ANI     {n:02X}H"),
        (Op::Xor, Some(Operand::Imm8(n)), None) => format!("XRI     {n:02X}H"),
        (Op::Or, Some(Operand::Imm8(n)), None) => format!("ORI     {n:02X}H"),
        (Op::Cp, Some(Operand::Imm8(n)), None) => format!("CPI     {n:02X}H"),

        // Control flow, Stack, Exchange, I/O
        (Op::Jp, Some(Operand::ImmAddr(nn)), None) => format!("JMP     {nn:04X}H"),
        (Op::Jp, Some(Operand::Cond(c)), Some(Operand::ImmAddr(nn))) => {
            format!("J{:<6} {nn:04X}H", cc(c))
        }
        (Op::Jp, Some(Operand::MemInd(Reg16::Hl)), None) => "PCHL".into(),
        (Op::Call, Some(Operand::ImmAddr(nn)), None) => format!("CALL    {nn:04X}H"),
        (Op::Call, Some(Operand::Cond(c)), Some(Operand::ImmAddr(nn))) => {
            format!("C{:<6} {nn:04X}H", cc(c))
        }
        (Op::Ret, None, None) => "RET".into(),
        (Op::Ret, Some(Operand::Cond(c)), None) => format!("R{}", cc(c)),
        (Op::Rst, Some(Operand::RstVec(v)), None) => format!("RST     {}", v / 8),
        (Op::Push, Some(Operand::Reg16(r)), None)
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Af) =>
        {
            format!("PUSH    {}", rp(r))
        }
        (Op::Pop, Some(Operand::Reg16(r)), None)
            if matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Af) =>
        {
            format!("POP     {}", rp(r))
        }
        (Op::Ex, Some(Operand::MemInd(Reg16::Sp)), Some(Operand::Reg16(Reg16::Hl))) => {
            "XTHL".into()
        }
        (Op::Ex, Some(Operand::Reg16(Reg16::De)), Some(Operand::Reg16(Reg16::Hl))) => "XCHG".into(),
        (Op::In, Some(Operand::Reg8(Reg8::A)), Some(Operand::IoImm(n))) => {
            format!("IN      {n:02X}H")
        }
        (Op::Out, Some(Operand::IoImm(n)), Some(Operand::Reg8(Reg8::A))) => {
            format!("OUT     {n:02X}H")
        }

        // Fallback to Zilog syntax for Z80/eZ80/LR35902 extensions
        _ => fmt_zilog(inst),
    }
}
