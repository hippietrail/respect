use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::{
    app::{App, Modal},
    browser::{BrowseLoc, EntryKind},
};

fn centered_rect(w: u16, h: u16, area: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(h),
            Constraint::Fill(1),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(w),
            Constraint::Fill(1),
        ])
        .split(vert[1])[1]
}

pub fn draw_modal(f: &mut Frame, app: &App) {
    let (title, body, w, h): (String, Vec<Line<'_>>, u16, u16) = match app.modal {
        Modal::None => return,
        Modal::PickCpu => (
            " Select CPU ".into(),
            vec![
                Line::from(" [1] Intel 8080"),
                Line::from(" [2] Zilog Z80"),
                Line::from(" [3] Sharp LR35902 (Game Boy)"),
                Line::from(" [4] Zilog eZ80"),
                Line::from(" [Esc] Cancel"),
            ],
            36,
            8,
        ),
        Modal::PickSyntax => (
            " Select Syntax ".into(),
            vec![
                Line::from(" [1] Zilog"),
                Line::from(" [2] Intel 8080"),
                Line::from(" [3] RGBDS"),
                Line::from(" [Esc] Cancel"),
            ],
            32,
            7,
        ),
        Modal::MapRegion { field } => {
            let hi = Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD);
            let lo = Style::default().fg(Color::White);
            (
                " Map Region from Cursor ".into(),
                vec![
                    Line::from(format!(" Start File Offset : {:05X}", app.cursor_off)),
                    Line::from(Span::styled(
                        format!(" Base Address (hex): {}_", app.input_a),
                        if field == 0 { hi } else { lo },
                    )),
                    Line::from(Span::styled(
                        format!(" End Offset (hex)  : {}_", app.input_b),
                        if field == 1 { hi } else { lo },
                    )),
                    Line::from(" [Tab] Switch  [Enter] Apply  [Esc] Cancel"),
                ],
                46,
                7,
            )
        }
        Modal::Goto { by_addr } => {
            let kind_lbl = if by_addr {
                "Memory Addr (hex)"
            } else {
                "File Offset (hex)"
            };
            (
                " Goto Address / Offset ".into(),
                vec![
                    Line::from(format!(" {kind_lbl}: {}_", app.input_a)),
                    Line::from(" [Tab] Addr/Offset  [Enter] Jump  [Esc] Cancel"),
                ],
                50,
                5,
            )
        }
        Modal::ConfirmSna => (
            " 48K .SNA Detected ".into(),
            vec![
                Line::from(" Switch CPU to Z80 and Syntax to Zilog?"),
                Line::from(" [Y / Enter] Apply Z80 + Zilog"),
                Line::from(" [N / Esc]   Keep current CPU & Syntax"),
            ],
            44,
            5,
        ),
        Modal::Browse => {
            let Some(b) = &app.browser else {
                return;
            };
            let hdr = match &b.loc {
                BrowseLoc::Dir(p) => format!(" Dir: {} ", p.display()),
                BrowseLoc::Zip(p) => format!(" Zip: {} ", p.display()),
            };
            let max_vis = 14usize;
            let skip = b.sel.saturating_sub(max_vis / 2);
            let mut rows = Vec::with_capacity(max_vis);
            for (idx, ent) in b.entries.iter().enumerate().skip(skip).take(max_vis) {
                let tag = match ent.kind {
                    EntryKind::Parent => "[UP] ",
                    EntryKind::Dir => "[DIR]",
                    EntryKind::Zip => "[ZIP]",
                    EntryKind::File => "     ",
                };
                let style = if idx == b.sel {
                    Style::default()
                        .bg(Color::Rgb(44, 50, 60))
                        .fg(Color::Rgb(229, 192, 123))
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Rgb(171, 178, 191))
                };
                rows.push(Line::from(Span::styled(
                    format!(" {tag} {:<38} {:>8}", ent.name, ent.size),
                    style,
                )));
            }
            (hdr, rows, 62, (max_vis as u16) + 2)
        }
    };

    let popup = centered_rect(w, h, f.area());
    f.render_widget(Clear, popup);
    let block = Paragraph::new(body).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .style(Style::default().fg(Color::Cyan)),
    );
    f.render_widget(block, popup);
}
