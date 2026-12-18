use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use respect_core::arch::Cpu;

use crate::app::{App, Modal};
use crate::ui_modal::draw_modal;

fn btn<'a>(key: &'a str, label: &'a str, active: bool) -> Vec<Span<'a>> {
    let key_style = Style::default()
        .fg(Color::Rgb(15, 18, 25))
        .bg(Color::Rgb(86, 182, 194))
        .add_modifier(Modifier::BOLD);
    let lbl_style = if active {
        Style::default()
            .fg(Color::Rgb(229, 192, 123))
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Rgb(171, 178, 191))
    };
    vec![
        Span::styled(format!(" {key} "), key_style),
        Span::styled(format!(" {label}  "), lbl_style),
    ]
}

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top toolbar
            Constraint::Min(5),    // Disassembly view
            Constraint::Length(2), // Region & status footer
        ])
        .split(f.area());

    // 1. Toolbar
    let cpu_lbl = format!("CPU:{}", app.cpu.name());
    let syn_lbl = format!("Syn:{}", app.syntax.name());
    let mut bar = Vec::new();
    bar.extend(btn("c/C", &cpu_lbl, true));
    bar.extend(btn("s/S", &syn_lbl, true));
    if app.cpu == Cpu::Ez80 {
        bar.extend(btn(
            "a",
            if app.adl { "ADL:24b" } else { "ADL:16b" },
            app.adl,
        ));
    }
    bar.extend(btn("o", "Open", false));
    bar.extend(btn("d", "Code/DB/DW", false));
    bar.extend(btn("m", "Map Addr", false));
    bar.extend(btn("g", "Goto", false));
    bar.extend(btn("q", "Quit", false));

    let toolbar = Paragraph::new(Line::from(bar)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" respect — {} ", app.path)),
    );
    f.render_widget(toolbar, chunks[0]);

    // 2. Disassembly listing
    let inner_rows = chunks[1].height.saturating_sub(2) as usize;
    let items = app.visible_insts(inner_rows);
    let mut lines = Vec::with_capacity(items.len());

    for (inst, text) in items {
        let is_cur = inst.off == app.cursor_off;
        let bytes_end = (inst.off + inst.len).min(app.buf.len());
        let hex_bytes: String = app.buf[inst.off..bytes_end]
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");

        let row_style = if is_cur {
            Style::default()
                .bg(Color::Rgb(44, 50, 60))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let marker = if is_cur { ">" } else { " " };
        let line = Line::from(vec![
            Span::styled(
                format!("{marker} {:04X} ", inst.pc),
                Style::default().fg(Color::Rgb(152, 195, 121)),
            ),
            Span::styled(
                format!("[{:05X}] ", inst.off),
                Style::default().fg(Color::Rgb(92, 99, 112)),
            ),
            Span::styled(
                format!("{hex_bytes:<14} "),
                Style::default().fg(Color::Rgb(86, 182, 194)),
            ),
            Span::styled(text, Style::default().fg(Color::Rgb(220, 223, 228))),
        ])
        .style(row_style);
        lines.push(line);
    }

    let list = Paragraph::new(lines).block(Block::default().borders(Borders::ALL));
    f.render_widget(list, chunks[1]);

    // 3. Footer (Region info + status)
    let reg_info = match app.map.find(app.cursor_off) {
        Some(r) => format!(
            "Region {:04X}..{:04X} -> {:04X}h [{}] ({} regions)",
            r.start,
            r.end,
            r.base_pc,
            r.kind.label(),
            app.map.regions().len()
        ),
        None => "Unmapped".into(),
    };
    let footer = Paragraph::new(vec![
        Line::from(Span::styled(reg_info, Style::default().fg(Color::Yellow))),
        Line::from(Span::styled(&app.status, Style::default().fg(Color::Gray))),
    ]);
    f.render_widget(footer, chunks[2]);

    if app.modal != Modal::None {
        draw_modal(f, app);
    }
}
