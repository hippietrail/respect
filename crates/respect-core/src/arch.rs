#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cpu {
    I8080,
    Z80,
    Lr35902,
    Ez80,
}

impl Cpu {
    pub const ALL: [Cpu; 4] = [Cpu::I8080, Cpu::Z80, Cpu::Lr35902, Cpu::Ez80];

    pub fn name(self) -> &'static str {
        match self {
            Cpu::I8080 => "8080",
            Cpu::Z80 => "Z80",
            Cpu::Lr35902 => "LR35902",
            Cpu::Ez80 => "eZ80",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Cpu::I8080 => Cpu::Z80,
            Cpu::Z80 => Cpu::Lr35902,
            Cpu::Lr35902 => Cpu::Ez80,
            Cpu::Ez80 => Cpu::I8080,
        }
    }

    pub fn has_cb(self) -> bool {
        !matches!(self, Cpu::I8080)
    }

    pub fn has_ed(self) -> bool {
        matches!(self, Cpu::Z80 | Cpu::Ez80)
    }

    pub fn has_idx(self) -> bool {
        matches!(self, Cpu::Z80 | Cpu::Ez80)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syntax {
    Zilog,
    Intel,
    Rgbds,
}

impl Syntax {
    pub fn name(self) -> &'static str {
        match self {
            Syntax::Zilog => "Zilog",
            Syntax::Intel => "Intel",
            Syntax::Rgbds => "RGBDS",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Syntax::Zilog => Syntax::Intel,
            Syntax::Intel => Syntax::Rgbds,
            Syntax::Rgbds => Syntax::Zilog,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexReg {
    Ix,
    Iy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ez80Suffix {
    Sis,
    Lis,
    Sil,
    Lil,
}

#[derive(Debug, Clone, Copy)]
pub struct DecodeCtx {
    pub cpu: Cpu,
    pub adl: bool,
    pub idx: Option<IndexReg>,
    pub suffix: Option<Ez80Suffix>,
}

impl DecodeCtx {
    pub fn new(cpu: Cpu, adl: bool) -> Self {
        Self {
            cpu,
            adl: adl && cpu == Cpu::Ez80,
            idx: None,
            suffix: None,
        }
    }

    pub fn imm_width(self) -> usize {
        if self.cpu != Cpu::Ez80 {
            return 2;
        }
        match self.suffix {
            Some(Ez80Suffix::Sis | Ez80Suffix::Lis) => 2,
            Some(Ez80Suffix::Sil | Ez80Suffix::Lil) => 3,
            None => {
                if self.adl {
                    3
                } else {
                    2
                }
            }
        }
    }
}
