use crate::map::{MemMap, RegionKind};

pub struct LoadedImage {
    pub label: String,
    pub buf: Vec<u8>,
    pub map: MemMap,
    pub start_off: usize,
    pub suggest_z80: bool,
    pub note: Option<String>,
}

fn sna48_entry(buf: &[u8]) -> (usize, String) {
    let sp = u16::from_le_bytes([buf[0x17], buf[0x18]]) as usize;
    if (0x4000..=0xFFFE).contains(&sp) {
        let stk_off = 0x001B + (sp - 0x4000);
        let pc = u16::from_le_bytes([buf[stk_off], buf[stk_off + 1]]) as usize;
        if pc >= 0x4000 {
            return (
                0x001B + (pc - 0x4000),
                format!("48K SNA (SP={sp:04X}h, PC={pc:04X}h)"),
            );
        }
        return (
            0x001B,
            format!("48K SNA (SP={sp:04X}h, ROM PC={pc:04X}h -> 4000h)"),
        );
    }
    (0x001B, format!("48K SNA (SP={sp:04X}h -> 4000h)"))
}

pub fn load_bytes(name: &str, buf: Vec<u8>) -> Result<LoadedImage, &'static str> {
    let lower = name.to_ascii_lowercase();

    if lower.ends_with(".sna") && matches!(buf.len(), 131_103 | 147_487) {
        return Err("128K .SNA not yet supported");
    }

    // 48K ZX Spectrum .SNA snapshot: 27-byte header + 49152 bytes RAM (0x4000..=0xFFFF)
    if lower.ends_with(".sna") && buf.len() == 49_179 {
        let (start_off, note) = sna48_entry(&buf);
        let mut map = MemMap::flat(buf.len(), 0x0000);
        map.set_region(0x0000, 0x001B, 0x0000, RegionKind::DataBytes);
        map.set_region(0x001B, buf.len(), 0x4000, RegionKind::Code);
        return Ok(LoadedImage {
            label: format!("{name} [48K SNA]"),
            buf,
            map,
            start_off,
            suggest_z80: true,
            note: Some(note),
        });
    }

    Ok(LoadedImage {
        label: name.to_string(),
        map: MemMap::flat(buf.len(), 0x0000),
        buf,
        start_off: 0,
        suggest_z80: false,
        note: None,
    })
}
