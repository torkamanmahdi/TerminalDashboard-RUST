//! Process panel: a sortable, scrollable table of running processes.

use ratatui::{
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Cell, Row, Table},
    Frame,
};

use crate::app::{App, SortBy};
use crate::theme;
use crate::ui::panel;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let title = format!(
        "Processes  ·  {} total  ·  sorted by {} ▼",
        app.metrics.process_count,
        app.sort_by.label()
    );
    let block = panel(&title);

    let header_cells = [
        ("PID", SortBy::Pid),
        ("NAME", SortBy::Name),
        ("CPU%", SortBy::Cpu),
        ("MEM", SortBy::Memory),
        ("DISK R/W", SortBy::Disk),
        ("STATUS", SortBy::Pid),
        ("TIME", SortBy::Pid),
    ]
    .iter()
    .map(|(label, col)| {
        let active = *col == app.sort_by && *label != "STATUS" && *label != "TIME";
        let style = if active {
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else {
            Style::default()
                .fg(theme::MUTED)
                .add_modifier(Modifier::BOLD)
        };
        Cell::from(*label).style(style)
    })
    .collect::<Vec<_>>();
    let header = Row::new(header_cells).height(1);

    let rows: Vec<Row> = app
        .visible_procs
        .iter()
        .map(|p| {
            let cpu_color = theme::usage_color(p.cpu.min(100.0));
            Row::new(vec![
                Cell::from(p.pid.to_string()).style(Style::default().fg(theme::MUTED)),
                Cell::from(truncate(&p.name, 28))
                    .style(Style::default().fg(theme::ACCENT_2)),
                Cell::from(format!("{:5.1}", p.cpu)).style(Style::default().fg(cpu_color)),
                Cell::from(theme::fmt_bytes(p.mem)).style(Style::default().fg(theme::GOOD)),
                Cell::from(format!(
                    "{}/{}",
                    theme::fmt_bytes(p.disk_read),
                    theme::fmt_bytes(p.disk_written)
                ))
                .style(Style::default().fg(theme::MUTED)),
                Cell::from(p.status.clone()).style(Style::default().fg(theme::MUTED)),
                Cell::from(theme::fmt_duration(p.run_time))
                    .style(Style::default().fg(theme::MUTED)),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(8),
        Constraint::Min(18),
        Constraint::Length(6),
        Constraint::Length(10),
        Constraint::Length(20),
        Constraint::Length(10),
        Constraint::Length(11),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .row_highlight_style(
            Style::default()
                .bg(theme::BORDER)
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(Span::styled("▶ ", Style::default().fg(theme::ACCENT)))
        .column_spacing(1);

    f.render_stateful_widget(table, area, &mut app.table_state);

    // Footer hint inside the panel when empty.
    if app.visible_procs.is_empty() {
        let empty = Line::from(Span::styled(
            "  (no processes)",
            Style::default().fg(theme::MUTED),
        ));
        f.render_widget(ratatui::widgets::Paragraph::new(empty), area);
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
