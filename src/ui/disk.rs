//! Disk panel: aggregate I/O rate and a per-volume capacity list.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::metrics::Metrics;
use crate::theme;
use crate::ui::panel;

pub fn draw(f: &mut Frame, area: Rect, m: &Metrics) {
    let block = panel("Disk");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(inner);

    // I/O rate header.
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  R ", Style::default().fg(theme::MUTED)),
            Span::styled(
                theme::fmt_rate(m.disk_read_rate),
                Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
            ),
            Span::styled("   W ", Style::default().fg(theme::MUTED)),
            Span::styled(
                theme::fmt_rate(m.disk_write_rate),
                Style::default()
                    .fg(theme::ACCENT_2)
                    .add_modifier(Modifier::BOLD),
            ),
        ])),
        rows[0],
    );

    // Per-volume rows.
    let width = rows[1].width as usize;
    let bar_w = width.saturating_sub(34).clamp(6, 22);
    let mut lines: Vec<Line> = Vec::new();
    for d in &m.disks_list {
        let pct = d.used_pct();
        let color = theme::usage_color(pct);
        let mount = truncate(&d.mount, 10);
        lines.push(Line::from(vec![
            Span::styled(format!("{:<10} ", mount), Style::default().fg(theme::ACCENT)),
            Span::styled(theme::bar(pct, bar_w), Style::default().fg(color)),
            Span::styled(format!(" {pct:3.0}%", ), Style::default().fg(color)),
        ]));
        lines.push(Line::from(vec![
            Span::styled(
                format!(
                    "  {} free of {}",
                    theme::fmt_bytes(d.available),
                    theme::fmt_bytes(d.total)
                ),
                Style::default().fg(theme::MUTED),
            ),
            Span::styled(
                format!(
                    "  [{}{}]",
                    d.fs,
                    if d.removable { " ⏏" } else { "" }
                ),
                Style::default().fg(theme::BORDER),
            ),
        ]));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "  no volumes detected",
            Style::default().fg(theme::MUTED),
        )));
    }
    f.render_widget(Paragraph::new(lines), rows[1]);
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
