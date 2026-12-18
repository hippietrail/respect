use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use respect_core::{
    arch::{Cpu, Syntax},
    dialect::{in_8080, in_z80},
    format::{LoadedImage, load_bytes},
    ir::Inst,
    map::{MemMap, RegionKind},
    {decode_at, format_inst},
};

use crate::{browser::Browser, theme::ThemeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialectFlag {
    Off,
    Non8080,
    NonZ80,
}

impl DialectFlag {
    pub fn label(self) -> &'static str {
        match self {
            DialectFlag::Off => "Ext:Off",
            DialectFlag::Non8080 => "Ext:!8080",
            DialectFlag::NonZ80 => "Ext:!Z80",
        }
    }
    pub fn next(self) -> Self {
        match self {
            DialectFlag::Off => DialectFlag::Non8080,
            DialectFlag::Non8080 => DialectFlag::NonZ80,
            DialectFlag::NonZ80 => DialectFlag::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    None,
    PickCpu,
    PickSyntax,
    MapRegion { field: usize },
    Goto { by_addr: bool },
    Browse,
    ConfirmSna,
}

pub struct App {
    pub path: String,
    pub buf: Vec<u8>,
    pub map: MemMap,
    pub cpu: Cpu,
    pub syntax: Syntax,
    pub adl: bool,
    pub theme: ThemeKind,
    pub dialect_flag: DialectFlag,
    pub cursor_off: usize,
    pub top_off: usize,
    pub modal: Modal,
    pub input_a: String,
    pub input_b: String,
    pub last_dir: PathBuf,
    pub browser: Option<Browser>,
    pub status: String,
}

impl App {
    pub fn new(path: String, buf: Vec<u8>) -> Self {
        let mut app = Self {
            path,
            buf: Vec::new(),
            map: MemMap::flat(0, 0),
            cpu: Cpu::Z80,
            syntax: Syntax::Zilog,
            adl: false,
            theme: ThemeKind::Speccy,
            dialect_flag: DialectFlag::Off,
            cursor_off: 0,
            top_off: 0,
            modal: Modal::None,
            input_a: String::new(),
            input_b: String::new(),
            last_dir: std::env::current_dir().unwrap_or_else(|_| ".".into()),

            browser: None,
            status: "Ready".into(),
        };
        if !buf.is_empty() {
            app.try_load_bytes(&app.path.clone(), buf);
        }
        app
    }

    pub fn try_load_bytes(&mut self, name: &str, buf: Vec<u8>) {
        match load_bytes(name, buf) {
            Ok(img) => self.load_image(img),
            Err(msg) => self.status = msg.to_string(),
        }
    }

    pub fn load_image(&mut self, img: LoadedImage) {
        let prompt_sna = img.suggest_z80 && (self.cpu != Cpu::Z80 || self.syntax != Syntax::Zilog);
        self.path = img.label;
        self.buf = img.buf;
        self.map = img.map;
        self.cursor_off = img.start_off;
        self.top_off = img.start_off;
        self.status = img
            .note
            .unwrap_or_else(|| format!("Loaded {} ({} bytes)", self.path, self.buf.len()));
        if prompt_sna {
            self.modal = Modal::ConfirmSna;
        }
    }

    pub fn is_ext(&self, inst: &Inst) -> bool {
        match self.dialect_flag {
            DialectFlag::Off => false,
            DialectFlag::Non8080 => !in_8080(inst),
            DialectFlag::NonZ80 => !in_z80(inst),
        }
    }

    pub fn visible_insts(&self, rows: usize) -> Vec<(Inst, String)> {
        let mut out = Vec::with_capacity(rows);
        let mut off = self.top_off;
        while out.len() < rows && off < self.buf.len() {
            let inst = decode_at(&self.buf, off, &self.map, self.cpu, self.adl);
            let step = inst.len.max(1);
            let text = format_inst(&inst, self.syntax);
            out.push((inst, text));
            off += step;
        }
        out
    }

    pub fn handle_key(&mut self, key: KeyEvent, page_rows: usize) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return true;
        }
        if self.modal != Modal::None {
            self.handle_modal_key(key);
            return false;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Down | KeyCode::Char('j') => self.move_down(1, page_rows),
            KeyCode::Up | KeyCode::Char('k') => self.move_up(1),
            KeyCode::PageDown => self.move_down(page_rows.saturating_sub(2), page_rows),
            KeyCode::PageUp => self.move_up(page_rows.saturating_sub(2)),
            KeyCode::Char('c') => self.cpu = self.cpu.next(),
            KeyCode::Char('C') => self.modal = Modal::PickCpu,
            KeyCode::Char('s') => self.syntax = self.syntax.next(),
            KeyCode::Char('S') => self.modal = Modal::PickSyntax,
            KeyCode::Char('a') if self.cpu == Cpu::Ez80 => self.adl = !self.adl,
            KeyCode::Char('t') => self.theme = self.theme.next(),
            KeyCode::Char('e') => self.dialect_flag = self.dialect_flag.next(),
            KeyCode::Char('x') => self.cycle_kind_at_cursor(),
            KeyCode::Char('m') => self.open_map_modal(),
            KeyCode::Char('g') => {
                let pc = self
                    .map
                    .find(self.cursor_off)
                    .map(|r| r.pc_at(self.cursor_off))
                    .unwrap_or(self.cursor_off as u32);
                self.input_a = format!("{pc:04X}");
                self.modal = Modal::Goto { by_addr: true };
            }
            KeyCode::Char('o') => match Browser::open_dir(self.last_dir.clone()) {
                Ok(b) => {
                    self.browser = Some(b);
                    self.modal = Modal::Browse;
                }
                Err(e) => self.status = format!("Browse error: {e}"),
            },
            KeyCode::Char(' ') | KeyCode::Char('f') | KeyCode::PageDown => {
                self.move_down(page_rows.saturating_sub(1), page_rows)
            }
            KeyCode::Char('b') | KeyCode::PageUp => self.move_up(page_rows.saturating_sub(1)),
            KeyCode::Char('u') => self.move_up((page_rows / 2).max(1)),
            KeyCode::Char('d') => self.move_down((page_rows / 2).max(1), page_rows),
            KeyCode::Home | KeyCode::Char('<') => {
                self.cursor_off = 0;
                self.top_off = 0;
            }
            KeyCode::End | KeyCode::Char('>') if !self.buf.is_empty() => {
                self.cursor_off = self.buf.len() - 1;
                self.top_off = self.cursor_off;
                self.move_up(page_rows.saturating_sub(2));
            }
            _ => {}
        }
        false
    }

    fn move_down(&mut self, steps: usize, page_rows: usize) {
        for _ in 0..steps {
            if self.cursor_off >= self.buf.len() {
                break;
            }
            let inst = decode_at(&self.buf, self.cursor_off, &self.map, self.cpu, self.adl);
            let next = self.cursor_off + inst.len.max(1);
            if next < self.buf.len() {
                self.cursor_off = next;
            }
        }
        let vis = self.visible_insts(page_rows);
        if let Some((last, _)) = vis.last() {
            if self.cursor_off > last.off {
                self.top_off = self.cursor_off;
            }
        }
    }

    fn move_up(&mut self, steps: usize) {
        for _ in 0..steps {
            if self.cursor_off == 0 {
                break;
            }
            let reg_start = self.map.find(self.cursor_off).map(|r| r.start).unwrap_or(0);
            let mut off = reg_start;
            let mut prev = reg_start;
            while off < self.cursor_off {
                prev = off;
                let inst = decode_at(&self.buf, off, &self.map, self.cpu, self.adl);
                off += inst.len.max(1);
            }
            self.cursor_off = prev;
            if self.cursor_off < self.top_off {
                self.top_off = self.cursor_off;
            }
        }
    }

    fn cycle_kind_at_cursor(&mut self) {
        let cur_kind = self
            .map
            .find(self.cursor_off)
            .map(|r| r.kind)
            .unwrap_or(RegionKind::Code);
        let next = cur_kind.next();
        self.map.set_kind_from(self.cursor_off, next);
        self.status = format!("Offset {:04X} -> {}", self.cursor_off, next.label());
    }

    fn open_map_modal(&mut self) {
        let pc = self
            .map
            .find(self.cursor_off)
            .map(|r| r.pc_at(self.cursor_off))
            .unwrap_or(0);
        let end = self
            .map
            .find(self.cursor_off)
            .map(|r| r.end)
            .unwrap_or(self.buf.len());
        self.input_a = format!("{pc:04X}");
        self.input_b = format!("{end:04X}");
        self.modal = Modal::MapRegion { field: 0 };
    }
}
