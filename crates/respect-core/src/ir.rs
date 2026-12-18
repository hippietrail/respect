use crate::arch::{Ez80Suffix, IndexReg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg8 {
    B,
    C,
    D,
    E,
    H,
    L,
    A,
    Ixh,
    Ixl,
    Iyh,
    Iyl,
    I,
    R,
    Mb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg16 {
    Bc,
    De,
    Hl,
    Sp,
    Af,
    AfAlt,
    Ix,
    Iy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    Nz,
    Z,
    Nc,
    C,
    Po,
    Pe,
    P,
    M,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitOp {
    Rlc,
    Rrc,
    Rl,
    Rr,
    Sla,
    Sra,
    Sll,
    Srl,
    Swap, // LR35902 0xCB 0x30..0x37
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntMode {
    Im0,
    Im1,
    Im2,
    Im01,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    // Load / Transfer / Stack
    Ld,
    Ldh,
    Ldi,
    Ldir,
    Ldd,
    Lddr,
    Push,
    Pop,
    Ex,
    Exx,
    // ALU
    Add,
    Adc,
    Sub,
    Sbc,
    And,
    Xor,
    Or,
    Cp,
    Inc,
    Dec,
    Daa,
    Cpl,
    Neg,
    Ccf,
    Scf,
    // Rotate / Shift / Bit
    Rlca,
    Rrca,
    Rla,
    Rra,
    Rld,
    Rrd,
    Rot(BitOp),
    Bit,
    Res,
    Set,
    // Control Flow
    Jp,
    Jr,
    Djnz,
    Call,
    Ret,
    Reti,
    Retn,
    Rst,
    // I/O & Block I/O
    In,
    Ini,
    Inir,
    Ind,
    Indr,
    Out,
    Outi,
    Otir,
    Outd,
    Otdr,
    // Block Compare
    Cpi,
    Cpir,
    Cpd,
    Cpdr,
    // System / Misc
    Nop,
    Halt,
    Stop,
    Di,
    Ei,
    Im(IntMode),
    // Fallback / Data Directives
    Db,
    Dw,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Reg8(Reg8),
    Reg16(Reg16),
    Cond(Cond),
    Bit(u8),
    Imm8(u8),
    Imm16(u16),
    ImmAddr(u32),
    Rel(i8),
    RstVec(u8),
    MemInd(Reg16),
    MemIdx(IndexReg, i8),
    MemAddr(u32),
    MemHighImm(u8), // LR35902 LDH (n), A
    MemHighC,       // LR35902 LDH (C), A
    IoImm(u8),
    IoC,
    HlInc,      // LR35902 (HL+)
    HlDec,      // LR35902 (HL-)
    SpDisp(i8), // LR35902 LD HL, SP+e
}

#[derive(Debug, Clone)]
pub struct Inst {
    pub off: usize,
    pub pc: u32,
    pub len: usize,
    pub op: Op,
    pub ops: [Option<Operand>; 3], // 3 operands covers DDCB/FDCB undocumented: LD r, RES b, (IX+d)
    pub suffix: Option<Ez80Suffix>,
}

impl Inst {
    pub fn new(off: usize, pc: u32, len: usize, op: Op) -> Self {
        Self {
            off,
            pc,
            len,
            op,
            ops: [None, None, None],
            suffix: None,
        }
    }

    pub fn op1(mut self, a: Operand) -> Self {
        self.ops[0] = Some(a);
        self
    }

    pub fn op2(mut self, a: Operand, b: Operand) -> Self {
        self.ops[0] = Some(a);
        self.ops[1] = Some(b);
        self
    }

    pub fn op3(mut self, a: Operand, b: Operand, c: Operand) -> Self {
        self.ops[0] = Some(a);
        self.ops[1] = Some(b);
        self.ops[2] = Some(c);
        self
    }
}
