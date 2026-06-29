//! Network panel: download/upload rates, totals, and a dual-series chart.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Chart, Dataset, GraphType, Paragraph},
    Frame,
};

use crate::metrics::Metrics;
use crate::theme;
use crate::ui::panel;

pub fn draw(f: &mut Frame, area: Rect, m: &Metrics) {
    let block = panel("Network");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // download
            Constraint::Length(1), // upload
            Constraint::Length(1), // totals
            Constraint::Length(1), // spacer/legend
            Constraint::Min(4),    // chart
        ])
        .split(inner);

    f.render_widget(
        Paragraph::new(rate_line("▼ down", m.net_rx_rate, theme::ACCENT)),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(rate_line("▲ up  ", m.net_tx_rate, theme::ACCENT_2)),
        rows[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  Σ ", Style::default().fg(theme::MUTED)),
            Span::styled(theme::fmt_bytes(m.net_rx_total), Style::default().fg(theme::ACCENT)),
            Span::styled(" rx  ", Style::default().fg(theme::MUTED)),
            Span::styled(theme::fmt_bytes(m.net_tx_total), Style::default().fg(theme::ACCENT_2)),
            Span::styled(" tx", Style::default().fg(theme::MUTED)),
        ])),
        rows[2],
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "history (KiB/s)",
            Style::default().fg(theme::MUTED),
        ))),
        rows[3],
    );

    // Dual-series chart, auto-scaled to the recent peak.
    let rx = m.net_rx_hist.points();
    let tx = m.net_tx_hist.points();
    let y_max = m
        .net_rx_hist
        .max()
        .max(m.net_tx_hist.max())
        .max(1.0)
        * 1.2;
    let datasets = vec![
        Dataset::default()
            .name("down")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(theme::ACCENT))
            .data(&rx),
        Dataset::default()
            .name("up")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(theme::ACCENT_2))
            .data(&tx),
    ];
    let chart = Chart::new(datasets)
        .x_axis(Axis::default().bounds([0.0, m.net_rx_hist.len() as f64]))
        .y_axis(
            Axis::default()
                .style(Style::default().fg(theme::BORDER))
                .bounds([0.0, y_max]),
        );
    f.render_widget(chart, rows[4]);
}

fn rate_line(label: &str, rate: f64, color: ratatui::style::Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("  {label}  "), Style::default().fg(theme::MUTED)),
        Span::styled(
            theme::fmt_rate(rate),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
    ])
}
