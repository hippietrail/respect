use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    Parent,
    Dir,
    Zip,
    File,
}

#[derive(Debug, Clone)]
pub struct BrowserEntry {
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub enum BrowseLoc {
    Dir(PathBuf),
    Zip(PathBuf),
}

pub struct Browser {
    pub loc: BrowseLoc,
    pub entries: Vec<BrowserEntry>,
    pub sel: usize,
}

impl Browser {
    pub fn open_dir(dir: PathBuf) -> io::Result<Self> {
        let mut entries = Vec::new();
        if dir.parent().is_some() {
            entries.push(BrowserEntry {
                name: "..".into(),
                kind: EntryKind::Parent,
                size: 0,
            });
        }
        let mut items = Vec::new();
        for ent in fs::read_dir(&dir)? {
            let ent = ent?;
            let meta = ent.metadata()?;
            let name = ent.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let kind = if meta.is_dir() {
                EntryKind::Dir
            } else if name.to_ascii_lowercase().ends_with(".zip") {
                EntryKind::Zip
            } else {
                EntryKind::File
            };
            items.push(BrowserEntry {
                name,
                kind,
                size: meta.len(),
            });
        }
        items.sort_by(|a, b| {
            let rank = |k: &EntryKind| match k {
                EntryKind::Parent => 0,
                EntryKind::Dir => 1,
                EntryKind::Zip => 2,
                EntryKind::File => 3,
            };
            rank(&a.kind)
                .cmp(&rank(&b.kind))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        entries.extend(items);
        Ok(Self {
            loc: BrowseLoc::Dir(dir),
            entries,
            sel: 0,
        })
    }

    pub fn open_zip(zip_path: PathBuf) -> io::Result<Self> {
        let file = File::open(&zip_path)?;
        let mut archive =
            ZipArchive::new(file).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut entries = vec![BrowserEntry {
            name: "..".into(),
            kind: EntryKind::Parent,
            size: 0,
        }];
        let mut items = Vec::new();
        for i in 0..archive.len() {
            let zf = archive
                .by_index(i)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            if zf.is_dir() {
                continue;
            }
            items.push(BrowserEntry {
                name: zf.name().to_string(),
                kind: EntryKind::File,
                size: zf.size(),
            });
        }
        items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        entries.extend(items);
        Ok(Self {
            loc: BrowseLoc::Zip(zip_path),
            entries,
            sel: 0,
        })
    }

    pub fn activate(&mut self) -> io::Result<Option<(String, Vec<u8>)>> {
        let Some(ent) = self.entries.get(self.sel).cloned() else {
            return Ok(None);
        };
        match (&self.loc, ent.kind) {
            (BrowseLoc::Dir(dir), EntryKind::Parent) => {
                if let Some(p) = dir.parent() {
                    *self = Self::open_dir(p.to_path_buf())?;
                }
            }
            (BrowseLoc::Zip(zp), EntryKind::Parent) => {
                let parent = zp.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
                *self = Self::open_dir(parent)?;
            }
            (BrowseLoc::Dir(dir), EntryKind::Dir) => {
                *self = Self::open_dir(dir.join(&ent.name))?;
            }
            (BrowseLoc::Dir(dir), EntryKind::Zip) => {
                *self = Self::open_zip(dir.join(&ent.name))?;
            }
            (BrowseLoc::Dir(dir), EntryKind::File) => {
                let path = dir.join(&ent.name);
                let data = fs::read(&path)?;
                return Ok(Some((ent.name, data)));
            }
            (BrowseLoc::Zip(zp), EntryKind::File) => {
                let file = File::open(zp)?;
                let mut archive = ZipArchive::new(file)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                let mut zf = archive
                    .by_name(&ent.name)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                let mut data = Vec::with_capacity(zf.size() as usize);
                zf.read_to_end(&mut data)?;
                let label = format!(
                    "{}!{}",
                    zp.file_name().unwrap_or_default().to_string_lossy(),
                    ent.name
                );
                return Ok(Some((label, data)));
            }
            _ => {}
        }
        Ok(None)
    }

    pub fn current_dir(&self) -> PathBuf {
        match &self.loc {
            BrowseLoc::Dir(d) => d.clone(),
            BrowseLoc::Zip(z) => z.parent().unwrap_or_else(|| Path::new(".")).to_path_buf(),
        }
    }

    pub fn jump_to_char(&mut self, ch: char) {
        let n = self.entries.len();
        if n == 0 {
            return;
        }
        let needle = ch.to_ascii_lowercase();
        for step in 1..=n {
            let idx = (self.sel + step) % n;
            let ent = &self.entries[idx];
            if ent.kind == EntryKind::Parent {
                continue;
            }
            if ent
                .name
                .chars()
                .next()
                .is_some_and(|c| c.to_ascii_lowercase() == needle)
            {
                self.sel = idx;
                return;
            }
        }
    }
}
