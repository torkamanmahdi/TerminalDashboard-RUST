//! Terminal Dashboard — a real-time system monitor TUI.
//!
//! Panels: CPU (global + per-core), Memory (RAM/swap), Network, Disk and a
//! sortable process table. Built on `ratatui` + `crossterm` + `sysinfo`.

mod app;
mod event;
mod metrics;
mod theme;
mod ui;

use std::time::Duration;

use crossterm::event::KeyEventKind;

use app::App;
use event::{Event, EventLoop};

/// Live refresh interval. `sysinfo` needs ≥200ms between CPU refreshes.
const TICK: Duration = Duration::from_millis(1000);

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new();
    let mut events = EventLoop::new(TICK);

    let result = run(&mut terminal, &mut app, &mut events);

    ratatui::restore();
    result
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    app: &mut App,
    events: &mut EventLoop,
) -> std::io::Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, app))?;

        match events.next()? {
            Event::Key(key) => {
                // Ignore key-release events (Windows reports both).
                if key.kind != KeyEventKind::Release {
                    app.on_key(key);
                }
            }
            Event::Tick => app.on_tick(),
            Event::Resize => { /* redraw on next loop iteration */ }
        }
    }
    Ok(())
}
