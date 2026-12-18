mod app;
mod app_modal;
mod browser;
mod theme;
mod ui_main;
mod ui_modal;

use std::{
    io::{self, stdout},
    path::PathBuf,
    time::Duration,
};

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{app::App, browser::Browser};

fn run(app: &mut App) -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(out);
    let mut term = Terminal::new(backend)?;

    let res = loop {
        term.draw(|f| ui_main::draw(f, app))?;
        let page_rows = term.size()?.height.saturating_sub(7) as usize;
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key(key, page_rows.max(1)) {
                    break Ok(());
                }
            }
        }
    };

    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen)?;
    term.show_cursor()?;
    res
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut app = match args.next() {
        Some(p) => {
            let pb = PathBuf::from(&p);
            let meta = std::fs::metadata(&pb)?;
            if meta.is_dir() {
                let mut a = App::new("<no file>".into(), Vec::new());
                a.last_dir = pb.clone();
                a.browser = Some(Browser::open_dir(pb)?);
                a.modal = app::Modal::Browse;
                a
            } else if p.to_ascii_lowercase().ends_with(".zip") {
                let mut a = App::new("<no file>".into(), Vec::new());
                if let Some(parent) = pb.parent().filter(|d| !d.as_os_str().is_empty()) {
                    a.last_dir = parent.to_path_buf();
                }
                a.browser = Some(Browser::open_zip(pb)?);
                a.modal = app::Modal::Browse;
                a
            } else {
                let data = std::fs::read(&pb)?;
                let mut a = App::new(p, data);
                if let Some(parent) = pb.parent().filter(|d| !d.as_os_str().is_empty()) {
                    a.last_dir = parent.to_path_buf();
                }
                a
            }
        }
        None => App::new(
            "<demo-z80>".into(),
            vec![
                0xF3, 0x31, 0x00, 0x40, 0x21, 0x10, 0x00, 0x11, 0x00, 0x58, 0x01, 0x00, 0x03, 0xED,
                0xB0, 0xDD, 0x21, 0x34, 0x12, 0xDD, 0xCB, 0x02, 0x46, 0x20, 0xFA, 0xFB, 0xC9,
            ],
        ),
    };

    run(&mut app)
}
