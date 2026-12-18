#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionKind {
    Code,
    DataBytes,
    DataWords,
}

impl RegionKind {
    pub fn label(self) -> &'static str {
        match self {
            RegionKind::Code => "CODE",
            RegionKind::DataBytes => "DB",
            RegionKind::DataWords => "DW",
        }
    }

    pub fn next(self) -> Self {
        match self {
            RegionKind::Code => RegionKind::DataBytes,
            RegionKind::DataBytes => RegionKind::DataWords,
            RegionKind::DataWords => RegionKind::Code,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub start: usize, // file offset inclusive
    pub end: usize,   // file offset exclusive
    pub base_pc: u32, // virtual address at `start`
    pub kind: RegionKind,
    pub adl: Option<bool>, // per-region eZ80 ADL override
}

impl Region {
    #[inline]
    pub fn pc_at(&self, off: usize) -> u32 {
        self.base_pc.wrapping_add((off - self.start) as u32)
    }

    #[inline]
    pub fn contains(&self, off: usize) -> bool {
        off >= self.start && off < self.end
    }
}

#[derive(Debug, Clone)]
pub struct MemMap {
    regions: Vec<Region>,
}

impl MemMap {
    pub fn flat(file_len: usize, base_pc: u32) -> Self {
        let regions = if file_len == 0 {
            Vec::new()
        } else {
            vec![Region {
                start: 0,
                end: file_len,
                base_pc,
                kind: RegionKind::Code,
                adl: None,
            }]
        };
        Self { regions }
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    pub fn find(&self, off: usize) -> Option<&Region> {
        self.regions.iter().find(|r| r.contains(off))
    }

    pub fn offset_of_pc(&self, pc: u32) -> Option<usize> {
        for r in &self.regions {
            let len = (r.end - r.start) as u32;
            let delta = pc.wrapping_sub(r.base_pc);
            if delta < len {
                return Some(r.start + delta as usize);
            }
        }
        None
    }

    /// Splits or updates the region containing `off` from `off..end` with a new `base_pc` and `kind`.
    pub fn set_region(&mut self, off: usize, end: usize, base_pc: u32, kind: RegionKind) {
        if off >= end {
            return;
        }
        let mut next = Vec::with_capacity(self.regions.len() + 2);
        for r in &self.regions {
            if r.end <= off || r.start >= end {
                next.push(*r);
                continue;
            }
            if r.start < off {
                next.push(Region { end: off, ..*r });
            }
            if r.end > end {
                let delta = (end - r.start) as u32;
                next.push(Region {
                    start: end,
                    base_pc: r.base_pc.wrapping_add(delta),
                    ..*r
                });
            }
        }
        next.push(Region {
            start: off,
            end,
            base_pc,
            kind,
            adl: None,
        });
        next.sort_by_key(|r| r.start);
        self.regions = next;
    }

    /// Splits the region at `off` (keeping its virtual PC continuous) and sets `kind` from `off` to region end.
    pub fn set_kind_from(&mut self, off: usize, kind: RegionKind) {
        let Some(r) = self.find(off).copied() else {
            return;
        };
        let new_pc = r.pc_at(off);
        self.set_region(off, r.end, new_pc, kind);
    }

    /// Re-bases virtual PC starting at `off` through the end of its current region.
    pub fn rebase_from(&mut self, off: usize, base_pc: u32) {
        let Some(r) = self.find(off).copied() else {
            return;
        };
        self.set_region(off, r.end, base_pc, r.kind);
    }
}
