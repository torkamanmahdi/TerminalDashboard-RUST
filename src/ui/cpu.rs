//! CPU panel: global gauge, usage history chart, and a per-core bar grid.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Chart, Dataset, Gauge, GraphType, Paragraph},
    Frame,
};

use crate::metrics::Metrics;
use crate::theme;
use crate::ui::panel;

pub fn draw(f: &mut Frame, area: Rect, m: &Metrics) {
    let block = panel("CPU");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // global gauge
            Constraint::Length(1), // spacer / label
            Constraint::Min(5),    // history chart
            Constraint::Length(1), // spacer
            Constraint::Min(2),    // per-core grid
        ])
        .split(inner);

    // --- Global usage gauge ---
    let usage = m.cpu_global;
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(theme::usage_color(usage)))
        .ratio((usage / 100.0).clamp(0.0, 1.0))
        .label(Span::styled(
            format!("{usage:5.1}%  total"),
            Style::default()
                .fg(theme::usage_color(usage))
                .add_modifier(Modifier::BOLD),
        ));
    f.render_widget(gauge, rows[0]);

    // Average current core frequency (GHz) alongside the history label.
    let avg_freq = if m.cores.is_empty() {
        0
    } else {
        m.cores.iter().map(|c| c.freq_mhz).sum::<u64>() / m.cores.len() as u64
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("history (0–100%)", Style::default().fg(theme::MUTED)),
            Span::styled(
                format!("   ~{:.2} GHz", avg_freq as f64 / 1000.0),
                Style::default().fg(theme::ACCENT_2),
            ),
        ])),
        rows[1],
    );

    // --- History chart ---
    let points = m.cpu_hist.points();
    let datasets = vec![Dataset::default()
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(theme::ACCENT))
        .data(&points)];
    let chart = Chart::new(datasets)
        .x_axis(Axis::default().bounds([0.0, m.cpu_hist.len() as f64]))
        .y_axis(
            Axis::default()
                .style(Style::default().fg(theme::BORDER))
                .bounds([0.0, 100.0]),
        );
    f.render_widget(chart, rows[2]);

    // --- Per-core grid ---
    draw_cores(f, rows[4], m);
}

fn draw_cores(f: &mut Frame, area: Rect, m: &Metrics) {
    let cores = &m.cores;
    if cores.is_empty() || area.height == 0 {
        return;
    }

    let rows_avail = area.height as usize;
    let cols = cores.len().div_ceil(rows_avail).max(1);
    let per_col = cores.len().div_ceil(cols);

    let col_constraints: Vec<Constraint> =
        (0..cols).map(|_| Constraint::Ratio(1, cols as u32)).collect();
    let col_areas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(area);

    // Bar width adapts to the column width (minus label/percentage chrome).
    for (ci, col_area) in col_areas.iter().enumerate() {
        let bar_w = (col_area.width as usize).saturating_sub(13).clamp(4, 24);
        let mut lines: Vec<Line> = Vec::new();
        for li in 0..per_col {
            let idx = ci * per_col + li;
            if idx >= cores.len() {
                break;
            }
            let core = &cores[idx];
            let color = theme::usage_color(core.usage);
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{:>2} ", idx),
                    Style::default().fg(theme::MUTED),
                ),
                Span::styled(theme::bar(core.usage, bar_w), Style::default().fg(color)),
                Span::styled(format!(" {:4.0}%", core.usage), Style::default().fg(color)),
            ]));
        }
        f.render_widget(Paragraph::new(lines), *col_area);
    }
}
