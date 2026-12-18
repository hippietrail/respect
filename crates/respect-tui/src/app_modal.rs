use crossterm::event::{KeyCode, KeyEvent};
use respect_core::{
    arch::{Cpu, Syntax},
    map::RegionKind,
};

use crate::app::{App, Modal};

impl App {
    pub(crate) fn handle_modal_key(&mut self, key: KeyEvent) {
        match self.modal {
            Modal::None => {}
            Modal::PickCpu => match key.code {
                KeyCode::Esc => self.modal = Modal::None,
                KeyCode::Char('1') => {
                    self.cpu = Cpu::I8080;
                    self.modal = Modal::None;
                }
                KeyCode::Char('2') => {
                    self.cpu = Cpu::Z80;
                    self.modal = Modal::None;
                }
                KeyCode::Char('3') => {
                    self.cpu = Cpu::Lr35902;
                    self.modal = Modal::None;
                }
                KeyCode::Char('4') => {
                    self.cpu = Cpu::Ez80;
                    self.modal = Modal::None;
                }
                _ => {}
            },
            Modal::PickSyntax => match key.code {
                KeyCode::Esc => self.modal = Modal::None,
                KeyCode::Char('1') => {
                    self.syntax = Syntax::Zilog;
                    self.modal = Modal::None;
                }
                KeyCode::Char('2') => {
                    self.syntax = Syntax::Intel;
                    self.modal = Modal::None;
                }
                KeyCode::Char('3') => {
                    self.syntax = Syntax::Rgbds;
                    self.modal = Modal::None;
                }
                _ => {}
            },
            Modal::MapRegion { field } => match key.code {
                KeyCode::Esc => self.modal = Modal::None,
                KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
                    self.modal = Modal::MapRegion { field: 1 - field };
                }
                KeyCode::Enter => {
                    if let (Ok(pc), Ok(end)) = (
                        u32::from_str_radix(self.input_a.trim(), 16),
                        usize::from_str_radix(self.input_b.trim(), 16),
                    ) {
                        let end_clamped = end.min(self.buf.len());
                        let kind = self
                            .map
                            .find(self.cursor_off)
                            .map(|r| r.kind)
                            .unwrap_or(RegionKind::Code);
                        self.map.set_region(self.cursor_off, end_clamped, pc, kind);
                        self.status = format!(
                            "Mapped {:04X}..{:04X} @ {:04X}h",
                            self.cursor_off, end_clamped, pc
                        );
                    }
                    self.modal = Modal::None;
                }
                KeyCode::Backspace => {
                    let target = if field == 0 {
                        &mut self.input_a
                    } else {
                        &mut self.input_b
                    };
                    target.pop();
                }
                KeyCode::Char(ch) if ch.is_ascii_hexdigit() => {
                    let target = if field == 0 {
                        &mut self.input_a
                    } else {
                        &mut self.input_b
                    };
                    if target.len() < 6 {
                        target.push(ch.to_ascii_uppercase());
                    }
                }
                _ => {}
            },
            Modal::Goto { by_addr } => match key.code {
                KeyCode::Esc => self.modal = Modal::None,
                KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
                    let next_mode = !by_addr;
                    self.input_a = if next_mode {
                        let pc = self
                            .map
                            .find(self.cursor_off)
                            .map(|r| r.pc_at(self.cursor_off))
                            .unwrap_or(0);
                        format!("{pc:04X}")
                    } else {
                        format!("{:04X}", self.cursor_off)
                    };
                    self.modal = Modal::Goto { by_addr: next_mode };
                }
                KeyCode::Enter => {
                    let target_off = if by_addr {
                        u32::from_str_radix(self.input_a.trim(), 16)
                            .ok()
                            .and_then(|pc| self.map.offset_of_pc(pc))
                    } else {
                        usize::from_str_radix(self.input_a.trim(), 16)
                            .ok()
                            .filter(|&off| off < self.buf.len())
                    };
                    match target_off {
                        Some(off) => {
                            self.cursor_off = off;
                            self.top_off = off;
                        }
                        None => self.status = "Address / offset not mapped".into(),
                    }
                    self.modal = Modal::None;
                }
                KeyCode::Backspace => {
                    self.input_a.pop();
                }
                KeyCode::Char(ch) if ch.is_ascii_hexdigit() => {
                    if self.input_a.len() < 6 {
                        self.input_a.push(ch.to_ascii_uppercase());
                    }
                }
                _ => {}
            },
            Modal::ConfirmSna => match key.code {
                KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                    self.cpu = Cpu::Z80;
                    self.syntax = Syntax::Zilog;
                    self.modal = Modal::None;
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N') => self.modal = Modal::None,
                _ => {}
            },
            Modal::Browse => {
                let Some(b) = self.browser.as_mut() else {
                    self.modal = Modal::None;
                    return;
                };
                match key.code {
                    KeyCode::Esc => self.modal = Modal::None,
                    KeyCode::Down | KeyCode::Char('j') => {
                        if b.sel + 1 < b.entries.len() {
                            b.sel += 1;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        b.sel = b.sel.saturating_sub(1);
                    }
                    KeyCode::Enter => match b.activate() {
                        Ok(Some((name, data))) => {
                            self.last_dir = b.current_dir();
                            self.modal = Modal::None;
                            self.try_load_bytes(&name, data);
                        }
                        Ok(None) => {}
                        Err(e) => {
                            self.status = format!("Open error: {e}");
                            self.modal = Modal::None;
                        }
                    },
                    KeyCode::Char(ch) if ch.is_ascii_alphanumeric() => {
                        b.jump_to_char(ch);
                    }
                    _ => {}
                }
            }
        }
    }
}
