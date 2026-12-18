use crate::{
    arch::{Cpu, Syntax},
    ir::{Inst, Op, Operand, Reg8, Reg16},
};

pub fn syntax_matches_cpu(cpu: Cpu, syntax: Syntax) -> bool {
    match cpu {
        Cpu::I8080 => matches!(syntax, Syntax::Intel | Syntax::Zilog),
        Cpu::Z80 | Cpu::Ez80 => matches!(syntax, Syntax::Zilog | Syntax::Intel),
        Cpu::Lr35902 => matches!(syntax, Syntax::Rgbds | Syntax::Zilog),
    }
}

pub fn in_8080(inst: &Inst) -> bool {
    if inst.suffix.is_some() {
        return false;
    }
    let op_ok = matches!(
        inst.op,
        Op::Ld
            | Op::Push
            | Op::Pop
            | Op::Ex
            | Op::Add
            | Op::Adc
            | Op::Sub
            | Op::Sbc
            | Op::And
            | Op::Xor
            | Op::Or
            | Op::Cp
            | Op::Inc
            | Op::Dec
            | Op::Daa
            | Op::Cpl
            | Op::Ccf
            | Op::Scf
            | Op::Rlca
            | Op::Rrca
            | Op::Rla
            | Op::Rra
            | Op::Jp
            | Op::Call
            | Op::Ret
            | Op::Rst
            | Op::In
            | Op::Out
            | Op::Nop
            | Op::Halt
            | Op::Di
            | Op::Ei
            | Op::Db
            | Op::Dw
            | Op::Invalid
    );
    if !op_ok {
        return false;
    }
    inst.ops.iter().flatten().all(|o| match o {
        Operand::Reg8(r) => matches!(
            r,
            Reg8::B | Reg8::C | Reg8::D | Reg8::E | Reg8::H | Reg8::L | Reg8::A
        ),
        Operand::Reg16(r) => matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp | Reg16::Af),
        Operand::MemInd(r) => matches!(r, Reg16::Bc | Reg16::De | Reg16::Hl | Reg16::Sp),
        Operand::ImmAddr(a) | Operand::MemAddr(a) => *a <= 0xFFFF,
        Operand::Cond(_)
        | Operand::Imm8(_)
        | Operand::Imm16(_)
        | Operand::RstVec(_)
        | Operand::IoImm(_) => true,
        _ => false,
    })
}

pub fn in_z80(inst: &Inst) -> bool {
    if inst.suffix.is_some() {
        return false;
    }
    if matches!(inst.op, Op::Ldh | Op::Stop) {
        return false;
    }
    inst.ops.iter().flatten().all(|o| match o {
        Operand::Reg8(Reg8::Mb)
        | Operand::MemHighImm(_)
        | Operand::MemHighC
        | Operand::HlInc
        | Operand::HlDec
        | Operand::SpDisp(_) => false,
        Operand::ImmAddr(a) | Operand::MemAddr(a) => *a <= 0xFFFF,
        _ => true,
    })
}
