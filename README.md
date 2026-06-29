# Terminal Dashboard

A system monitor that runs in the terminal. It shows live CPU, memory,
network, disk and process info in a single screen.

Written in Rust using ratatui, crossterm and sysinfo.

## What it shows

- CPU: overall load, per-core bars, a history graph and average clock speed
- Memory: RAM and swap usage with a small history sparkline
- Network: download and upload rates, totals, and a graph of both
- Disk: free/used space per volume plus read and write throughput
- Processes: a table you can sort and scroll through

## Requirements

You need a Rust toolchain. Any recent stable version works (1.74 or newer).
If you don't have it, get it from https://rustup.rs or install with winget:

```powershell
winget install Rustlang.Rustup
```

After installing, close and reopen the terminal so `cargo` is on your PATH,
then check it:

```powershell
cargo --version
```

If `cargo` is still not found, it lives in `%USERPROFILE%\.cargo\bin`. You can
add that folder to your PATH or call it directly.

## Build and run

From the project folder:

```powershell
cargo run --release
```

The first build downloads the dependencies and takes a bit. After that it's
fast. To build the binary without running it:

```powershell
cargo build --release
```

The executable ends up at `target\release\terminal-dashboard.exe`. You can copy
it anywhere and run it on its own.

A wide terminal with truecolor support (Windows Terminal works well) gives the
best result, since the graphs use Unicode characters and 24-bit colors.

## Keys

| Key | Action |
|-----|--------|
| `q`, `Esc`, `Ctrl-C` | quit |
| `p` or `Space` | pause/resume updates |
| `s` | change process sort (CPU, MEM, DISK, PID, NAME) |
| `Up`/`Down` or `j`/`k` | move the selection in the process table |
| `PgUp`/`PgDn` | jump ten rows |
| `Home`/`End` | first/last process |
| `h` or `?` | toggle the help screen |

## Notes

Bars and gauges turn amber above 60% and red above 85%. Network history is
plotted in KiB/s and the graph scales itself to the recent peak. The number of
columns used for the per-core CPU bars adjusts to the terminal width.

## Project layout

```
src/
  main.rs       terminal setup and the main loop
  app.rs        app state and key handling
  event.rs      input and tick loop
  metrics.rs    data collection from sysinfo plus history buffers
  theme.rs      colors and formatting helpers
  ui.rs         overall layout, header, footer, help
  ui/
    cpu.rs
    memory.rs
    network.rs
    disk.rs
    process.rs
```

## License

MIT.
