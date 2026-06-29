//! Color palette and small styling helpers shared across the UI.

use ratatui::style::Color;

/// Primary accent — used for titles, highlights and the active selection.
pub const ACCENT: Color = Color::Rgb(0x56, 0xD3, 0xC9); // teal/cyan
/// Secondary accent — network transmit, secondary series.
pub const ACCENT_2: Color = Color::Rgb(0xC6, 0x7B, 0xF5); // violet
/// Muted text for labels and inactive elements.
pub const MUTED: Color = Color::Rgb(0x7A, 0x83, 0x90);
/// Default border color.
pub const BORDER: Color = Color::Rgb(0x39, 0x41, 0x4E);

pub const GOOD: Color = Color::Rgb(0x4A, 0xDE, 0x80); // green
pub const WARN: Color = Color::Rgb(0xFB, 0xBF, 0x24); // amber
pub const CRIT: Color = Color::Rgb(0xF8, 0x71, 0x71); // red

/// Pick a color for a 0..=100 utilization value (green -> amber -> red).
pub fn usage_color(pct: f64) -> Color {
    if pct < 60.0 {
        GOOD
    } else if pct < 85.0 {
        WARN
    } else {
        CRIT
    }
}

/// Render a Unicode block bar of `width` cells for a 0..=100 ratio.
pub fn bar(pct: f64, width: usize) -> String {
    let pct = pct.clamp(0.0, 100.0);
    let filled = ((pct / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let mut s = String::with_capacity(width);
    for _ in 0..filled {
        s.push('█');
    }
    for _ in filled..width {
        s.push('░');
    }
    s
}

/// Human-readable bytes (base 1024).
pub fn fmt_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut val = bytes as f64;
    let mut unit = 0;
    while val >= 1024.0 && unit < UNITS.len() - 1 {
        val /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.1} {}", val, UNITS[unit])
    }
}

/// Human-readable transfer rate (bytes per second).
pub fn fmt_rate(bytes_per_sec: f64) -> String {
    format!("{}/s", fmt_bytes(bytes_per_sec.max(0.0) as u64))
}

/// Format a duration in seconds as `Dd HH:MM:SS` (days dropped when zero).
pub fn fmt_duration(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    let s = secs % 60;
    if days > 0 {
        format!("{days}d {hours:02}:{mins:02}:{s:02}")
    } else {
        format!("{hours:02}:{mins:02}:{s:02}")
    }
}
