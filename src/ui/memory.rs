//! Memory panel: RAM and swap gauges plus a compact usage history sparkline.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Gauge, Paragraph, Sparkline},
    Frame,
};

use crate::metrics::Metrics;
use crate::theme;
use crate::ui::panel;

pub fn draw(f: &mut Frame, area: Rect, m: &Metrics) {
    let block = panel("Memory");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // RAM gauge
            Constraint::Length(1), // RAM detail
            Constraint::Length(1), // swap gauge
            Constraint::Length(1), // swap detail
            Constraint::Min(1),    // sparkline
        ])
        .split(inner);

    // RAM
    let mem_pct = m.mem_pct();
    f.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(theme::usage_color(mem_pct)))
            .ratio((mem_pct / 100.0).clamp(0.0, 1.0))
            .label(Span::styled(
                format!("RAM {mem_pct:4.1}%"),
                Style::default().add_modifier(Modifier::BOLD),
            )),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(detail_line(
            "used",
            m.mem_used,
            m.mem_total,
            theme::usage_color(mem_pct),
        )),
        rows[1],
    );

    // Swap
    let swap_pct = m.swap_pct();
    f.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(theme::usage_color(swap_pct)))
            .ratio((swap_pct / 100.0).clamp(0.0, 1.0))
            .label(Span::styled(
                if m.swap_total == 0 {
                    "SWAP  n/a".to_string()
                } else {
                    format!("SWAP {swap_pct:4.1}%")
                },
                Style::default().add_modifier(Modifier::BOLD),
            )),
        rows[2],
    );
    f.render_widget(
        Paragraph::new(detail_line(
            "swap",
            m.swap_used,
            m.swap_total,
            theme::usage_color(swap_pct),
        )),
        rows[3],
    );

    // History sparkline (RAM %).
    let spark_data = m.mem_hist.sparkline();
    let sparkline = Sparkline::default()
        .data(spark_data.iter().copied())
        .max(100)
        .style(Style::default().fg(theme::ACCENT_2));
    f.render_widget(sparkline, rows[4]);
}

fn detail_line(label: &str, used: u64, total: u64, color: ratatui::style::Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("  {label}: "), Style::default().fg(theme::MUTED)),
        Span::styled(theme::fmt_bytes(used), Style::default().fg(color)),
        Span::styled(
            format!(" / {}", theme::fmt_bytes(total)),
            Style::default().fg(theme::MUTED),
        ),
    ])
}
