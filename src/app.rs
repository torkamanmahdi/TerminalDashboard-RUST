//! Application state: owns the metrics and all interactive UI state.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use crate::metrics::{Metrics, ProcInfo};

/// How the process table is ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Cpu,
    Memory,
    Pid,
    Name,
    Disk,
}

impl SortBy {
    pub fn label(self) -> &'static str {
        match self {
            SortBy::Cpu => "CPU",
            SortBy::Memory => "MEM",
            SortBy::Pid => "PID",
            SortBy::Name => "NAME",
            SortBy::Disk => "DISK",
        }
    }
    /// Cycle to the next sort key (bound to the `s` shortcut).
    pub fn next(self) -> Self {
        match self {
            SortBy::Cpu => SortBy::Memory,
            SortBy::Memory => SortBy::Disk,
            SortBy::Disk => SortBy::Pid,
            SortBy::Pid => SortBy::Name,
            SortBy::Name => SortBy::Cpu,
        }
    }
}

pub struct App {
    pub metrics: Metrics,
    pub should_quit: bool,
    pub paused: bool,
    pub show_help: bool,
    pub sort_by: SortBy,
    pub table_state: TableState,
    /// Snapshot of the currently displayed (sorted) process rows.
    pub visible_procs: Vec<ProcInfo>,
}

impl App {
    pub fn new() -> Self {
        let metrics = Metrics::new();
        let mut app = Self {
            metrics,
            should_quit: false,
            paused: false,
            show_help: false,
            sort_by: SortBy::Cpu,
            table_state: TableState::default(),
            visible_procs: Vec::new(),
        };
        app.rebuild_process_view();
        app.table_state.select(Some(0));
        app
    }

    pub fn on_tick(&mut self) {
        if self.paused {
            return;
        }
        self.metrics.refresh();
        self.rebuild_process_view();
    }

    /// Re-sort the process snapshot according to the active sort key.
    fn rebuild_process_view(&mut self) {
        let mut procs = self.metrics.processes.clone();
        match self.sort_by {
            SortBy::Cpu => procs.sort_by(|a, b| cmp_f(b.cpu, a.cpu)),
            SortBy::Memory => procs.sort_by(|a, b| b.mem.cmp(&a.mem)),
            SortBy::Disk => procs.sort_by(|a, b| {
                (b.disk_read + b.disk_written).cmp(&(a.disk_read + a.disk_written))
            }),
            SortBy::Pid => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
            SortBy::Name => {
                procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }
        }
        self.visible_procs = procs;

        // Keep the selection within bounds.
        let len = self.visible_procs.len();
        match self.table_state.selected() {
            Some(i) if len == 0 => {
                let _ = i;
                self.table_state.select(None);
            }
            Some(i) if i >= len => self.table_state.select(Some(len - 1)),
            None if len > 0 => self.table_state.select(Some(0)),
            _ => {}
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true
            }
            KeyCode::Char('p') | KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('h') | KeyCode::Char('?') => self.show_help = !self.show_help,
            KeyCode::Char('s') => {
                self.sort_by = self.sort_by.next();
                self.rebuild_process_view();
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::PageDown => self.move_selection(10),
            KeyCode::PageUp => self.move_selection(-10),
            KeyCode::Home => {
                if !self.visible_procs.is_empty() {
                    self.table_state.select(Some(0));
                }
            }
            KeyCode::End => {
                if !self.visible_procs.is_empty() {
                    self.table_state.select(Some(self.visible_procs.len() - 1));
                }
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.visible_procs.len();
        if len == 0 {
            return;
        }
        let current = self.table_state.selected().unwrap_or(0) as isize;
        let next = (current + delta).clamp(0, len as isize - 1);
        self.table_state.select(Some(next as usize));
    }
}

fn cmp_f(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}
