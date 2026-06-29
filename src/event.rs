//! Terminal input + tick scheduling.
//!
//! Polls crossterm for key events and emits a `Tick` whenever the refresh
//! interval elapses, so the render loop never blocks.

use std::time::{Duration, Instant};

use crossterm::event::{self, Event as CtEvent, KeyEvent};

pub enum Event {
    Key(KeyEvent),
    Tick,
    Resize,
}

pub struct EventLoop {
    tick_rate: Duration,
    last_tick: Instant,
}

impl EventLoop {
    pub fn new(tick_rate: Duration) -> Self {
        Self {
            tick_rate,
            last_tick: Instant::now(),
        }
    }

    /// Block until the next input event or until the tick deadline is reached.
    pub fn next(&mut self) -> std::io::Result<Event> {
        let timeout = self
            .tick_rate
            .checked_sub(self.last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            match event::read()? {
                CtEvent::Key(key) => return Ok(Event::Key(key)),
                CtEvent::Resize(_, _) => return Ok(Event::Resize),
                _ => {}
            }
        }

        if self.last_tick.elapsed() >= self.tick_rate {
            self.last_tick = Instant::now();
            return Ok(Event::Tick);
        }

        // Spurious wakeup (non-key event before the tick): report a no-op tick
        // boundary by recursing once the loop is cheap.
        Ok(Event::Resize)
    }
}
