//! Top-level UI composition: overall layout, header, footer and help overlay.

mod cpu;
mod disk;
mod memory;
mod network;
mod process;

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::theme;

/// A bordered block with a styled title — the common chrome for every panel.
pub fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::BORDER))
        .title(Span::styled(
            format!(" {title} "),
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // content
            Constraint::Length(1), // footer
        ])
        .split(f.area());

    draw_header(f, root[0], app);

    let content = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(56), Constraint::Percentage(44)])
        .split(root[1]);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(38),
            Constraint::Percentage(30),
            Constraint::Percentage(32),
        ])
        .split(content[0]);

    cpu::draw(f, top[0], &app.metrics);

    let mid = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(top[1]);
    memory::draw(f, mid[0], &app.metrics);
    disk::draw(f, mid[1], &app.metrics);

    network::draw(f, top[2], &app.metrics);

    process::draw(f, content[1], app);

    draw_footer(f, root[2], app);

    if app.show_help {
        draw_help(f);
    }
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let h = &app.metrics.host;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::ACCENT));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(40),
            Constraint::Percentage(26),
        ])
        .split(inner);

    // Left: brand / title.
    let title = Line::from(vec![
        Span::styled(
            "❯ Terminal Dashboard",
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  ·  Rust TUI", Style::default().fg(theme::MUTED)),
    ]);
    let host = Line::from(vec![
        Span::styled(&h.hostname, Style::default().fg(theme::ACCENT_2)),
        Span::styled(
            format!("  {} {}", h.os, h.os_version),
            Style::default().fg(theme::MUTED),
        ),
    ]);
    f.render_widget(
        Paragraph::new(vec![title, host]),
        cols[0],
    );

    // Center: CPU / kernel.
    let cpu = Line::from(vec![
        Span::styled("CPU  ", Style::default().fg(theme::MUTED)),
        Span::styled(&h.cpu_brand, Style::default().fg(theme::ACCENT)),
    ]);
    let topology = Line::from(vec![
        Span::styled(
            format!(
                "{}P / {}L cores",
                h.physical_cores, h.logical_cores
            ),
            Style::default().fg(theme::ACCENT_2),
        ),
        Span::styled(
            format!("   kernel {}   {}", h.kernel, h.arch),
            Style::default().fg(theme::MUTED),
        ),
    ]);
    f.render_widget(Paragraph::new(vec![cpu, topology]), cols[1]);

    // Right: uptime / processes / status.
    let uptime = Line::from(vec![
        Span::styled("uptime ", Style::default().fg(theme::MUTED)),
        Span::styled(
            theme::fmt_duration(app.metrics.uptime()),
            Style::default()
                .fg(theme::GOOD)
                .add_modifier(Modifier::BOLD),
        ),
    ])
    .alignment(Alignment::Right);
    let status_span = if app.paused {
        Span::styled(
            "⏸ PAUSED",
            Style::default()
                .fg(theme::WARN)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled("● LIVE", Style::default().fg(theme::GOOD))
    };
    let status = Line::from(vec![
        Span::styled(
            format!("{} procs   ", app.metrics.process_count),
            Style::default().fg(theme::MUTED),
        ),
        status_span,
    ])
    .alignment(Alignment::Right);
    f.render_widget(Paragraph::new(vec![uptime, status]), cols[2]);
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let key = |k: String| Span::styled(k, Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD));
    let txt = |t: String| Span::styled(t, Style::default().fg(theme::MUTED));
    let line = Line::from(vec![
        key(" q".into()),
        txt(" quit  ".into()),
        key("p/space".into()),
        txt(" pause  ".into()),
        key("s".into()),
        txt(format!(" sort[{}]  ", app.sort_by.label())),
        key("↑/↓ j/k".into()),
        txt(" select  ".into()),
        key("h/?".into()),
        txt(" help".into()),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

fn draw_help(f: &mut Frame) {
    let area = centered_rect(56, 60, f.area());
    f.render_widget(Clear, area);
    let block = panel("Help & Shortcuts").border_style(Style::default().fg(theme::ACCENT));
    let lines = vec![
        Line::from(""),
        help_row("q  /  Esc  /  Ctrl-C", "Quit the dashboard"),
        help_row("p  /  Space", "Pause / resume live updates"),
        help_row("s", "Cycle process sort (CPU/MEM/DISK/PID/NAME)"),
        help_row("↑ ↓  /  j k", "Move selection in the process table"),
        help_row("PgUp / PgDn", "Jump 10 rows"),
        help_row("Home / End", "First / last process"),
        help_row("h  /  ?", "Toggle this help"),
        Line::from(""),
        Line::from(Span::styled(
            "  CPU/RAM bars turn amber > 60% and red > 85%.",
            Style::default().fg(theme::MUTED),
        )),
        Line::from(Span::styled(
            "  Network history is plotted in KiB/s.",
            Style::default().fg(theme::MUTED),
        )),
    ];
    let para = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: true });
    f.render_widget(para, area);
}

fn help_row(keys: &str, desc: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {:<22}", keys),
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(desc.to_string(), Style::default().fg(theme::MUTED)),
    ])
}

/// A rectangle `percent_x` × `percent_y` of `r`, centered.
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}
