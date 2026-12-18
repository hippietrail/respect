use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use respect_core::{arch::Cpu, dialect::syntax_matches_cpu};

use crate::{
    app::{App, DialectFlag, Modal},
    theme::Palette,
    ui_modal::draw_modal,
};

fn btn<'a>(key: &'a str, label: &'a str, active: bool, warn: bool, pal: Palette) -> Vec<Span<'a>> {
    let key_style = Style::default()
        .fg(pal.key_fg)
        .bg(pal.key_bg)
        .add_modifier(Modifier::BOLD);
    let lbl_style = if warn {
        Style::default()
            .fg(pal.warn_fg)
            .bg(pal.warn_bg)
            .add_modifier(Modifier::BOLD)
    } else if active {
        Style::default()
            .fg(pal.active_lbl)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(pal.dim_lbl)
    };
    vec![
        Span::styled(format!(" {key} "), key_style),
        Span::styled(format!(" {label} "), lbl_style),
    ]
}

pub fn draw(f: &mut Frame, app: &App) {
    let pal = app.theme.palette();
    let syn_ok = syntax_matches_cpu(app.cpu, app.syntax);
    f.render_widget(
        Block::default().style(Style::default().bg(pal.bg)),
        f.area(),
    );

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
    let ext_active = app.dialect_flag != DialectFlag::Off;
    let mut bar = Vec::new();
    bar.extend(btn("c/C", &cpu_lbl, true, false, pal));
    bar.extend(btn("s/S", &syn_lbl, true, !syn_ok, pal));
    if app.cpu == Cpu::Ez80 {
        let adl_lbl = if app.adl { "ADL:24b" } else { "ADL:16b" };
        bar.extend(btn("a", adl_lbl, app.adl, false, pal));
    }
    bar.extend(btn("t", app.theme.name(), true, false, pal));
    bar.extend(btn("e", app.dialect_flag.label(), ext_active, false, pal));
    bar.extend(btn("o", "Open", false, false, pal));
    bar.extend(btn("d", "Code/DB/DW", false, false, pal));
    bar.extend(btn("m", "Map Addr", false, false, pal));
    bar.extend(btn("g", "Goto", false, false, pal));
    bar.extend(btn("q", "Quit", false, false, pal));

    let toolbar = Paragraph::new(Line::from(bar)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(pal.border))
            .title(format!(" respect — {} ", app.path)),
    );
    f.render_widget(toolbar, chunks[0]);

    // 2. Disassembly listing
    let inner_rows = chunks[1].height.saturating_sub(2) as usize;
    let items = app.visible_insts(inner_rows);
    let mut lines = Vec::with_capacity(items.len());

    for (inst, text) in items {
        let is_cur = inst.off == app.cursor_off;
        let is_ext = app.is_ext(&inst);
        let bytes_end = (inst.off + inst.len).min(app.buf.len());
        let hex_bytes: String = app.buf[inst.off..bytes_end]
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");

        let row_style = if is_cur {
            Style::default().bg(pal.cur_bg).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let inst_style = if is_ext {
            Style::default()
                .fg(pal.ext_inst)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(pal.inst)
        };

        let marker = if is_cur { ">" } else { " " };
        let line = Line::from(vec![
            Span::styled(
                format!("{marker} {:04X} ", inst.pc),
                Style::default().fg(pal.pc),
            ),
            Span::styled(format!("[{:05X}] ", inst.off), Style::default().fg(pal.off)),
            Span::styled(format!("{hex_bytes:<14} "), Style::default().fg(pal.bytes)),
            Span::styled(text, inst_style),
        ])
        .style(row_style);
        lines.push(line);
    }

    let list = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(pal.border)),
    );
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
        Line::from(Span::styled(reg_info, Style::default().fg(pal.footer))),
        Line::from(Span::styled(&app.status, Style::default().fg(pal.status))),
    ]);
    f.render_widget(footer, chunks[2]);

    if app.modal != Modal::None {
        draw_modal(f, app);
    }
}
