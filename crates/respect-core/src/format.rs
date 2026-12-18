use crate::arch::{Cpu, Syntax};
use crate::map::{MemMap, RegionKind};

pub struct LoadedImage {
    pub label: String,
    pub buf: Vec<u8>,
    pub map: MemMap,
    pub cpu: Cpu,
    pub syntax: Syntax,
    pub start_off: usize,
}

pub fn load_bytes(name: &str, buf: Vec<u8>) -> LoadedImage {
    let lower = name.to_ascii_lowercase();

    // 48K ZX Spectrum .SNA snapshot: 27-byte header + 49152 bytes RAM (0x4000..=0xFFFF)
    if lower.ends_with(".sna") && buf.len() == 49_179 {
        let mut map = MemMap::flat(buf.len(), 0x0000);
        map.set_region(0x0000, 0x001B, 0x0000, RegionKind::DataBytes);
        map.set_region(0x001B, buf.len(), 0x4000, RegionKind::Code);
        return LoadedImage {
            label: format!("{name} [48K SNA]"),
            buf,
            map,
            cpu: Cpu::Z80,
            syntax: Syntax::Zilog,
            start_off: 0x001B,
        };
    }

    LoadedImage {
        label: name.to_string(),
        map: MemMap::flat(buf.len(), 0x0000),
        buf,
        cpu: Cpu::Z80,
        syntax: Syntax::Zilog,
        start_off: 0,
    }
}
