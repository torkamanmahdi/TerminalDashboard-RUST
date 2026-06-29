//! System metric collection on top of `sysinfo`.
//!
//! [`Metrics`] owns the long-lived `sysinfo` handles, refreshes them on every
//! tick, and keeps rolling history buffers so the UI can draw charts.

use std::collections::VecDeque;
use std::time::Instant;

use sysinfo::{Disks, Networks, Pid, ProcessesToUpdate, System};

/// Number of samples kept for the history charts.
pub const HISTORY_LEN: usize = 240;

/// A fixed-capacity ring buffer of `f64` samples for sparklines / charts.
#[derive(Debug, Clone)]
pub struct History {
    data: VecDeque<f64>,
    cap: usize,
}

impl History {
    pub fn new(cap: usize) -> Self {
        let mut data = VecDeque::with_capacity(cap);
        data.extend(std::iter::repeat(0.0).take(cap));
        Self { data, cap }
    }

    pub fn push(&mut self, v: f64) {
        if self.data.len() == self.cap {
            self.data.pop_front();
        }
        self.data.push_back(v);
    }

    pub fn max(&self) -> f64 {
        self.data.iter().cloned().fold(0.0_f64, f64::max)
    }

    /// `(x, y)` points for a `ratatui` chart, x in `0..len`.
    pub fn points(&self) -> Vec<(f64, f64)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v))
            .collect()
    }

    /// Recent samples as `u64`, oldest first — for `Sparkline`.
    pub fn sparkline(&self) -> Vec<u64> {
        self.data.iter().map(|&v| v.max(0.0) as u64).collect()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }
}

/// Per-core CPU sample.
#[derive(Debug, Clone)]
pub struct CoreInfo {
    pub usage: f64,
    pub freq_mhz: u64,
}

/// A single process row.
#[derive(Debug, Clone)]
pub struct ProcInfo {
    pub pid: Pid,
    pub name: String,
    pub cpu: f64,
    pub mem: u64,
    pub disk_read: u64,
    pub disk_written: u64,
    pub status: String,
    pub run_time: u64,
}

/// Static, immutable host facts gathered once at startup.
#[derive(Debug, Clone)]
pub struct HostInfo {
    pub hostname: String,
    pub os: String,
    pub os_version: String,
    pub kernel: String,
    pub arch: String,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
}

/// A mounted disk / volume.
#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub mount: String,
    pub fs: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
}

impl DiskInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }
    pub fn used_pct(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.used() as f64 / self.total as f64 * 100.0
        }
    }
}

pub struct Metrics {
    sys: System,
    networks: Networks,
    disks: Disks,
    last_refresh: Instant,

    pub host: HostInfo,

    // Live values
    pub cpu_global: f64,
    pub cores: Vec<CoreInfo>,
    pub mem_total: u64,
    pub mem_used: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub net_rx_rate: f64,
    pub net_tx_rate: f64,
    pub net_rx_total: u64,
    pub net_tx_total: u64,
    pub disk_read_rate: f64,
    pub disk_write_rate: f64,
    pub disks_list: Vec<DiskInfo>,
    pub processes: Vec<ProcInfo>,
    pub process_count: usize,

    // History
    pub cpu_hist: History,
    pub mem_hist: History,
    pub swap_hist: History,
    pub net_rx_hist: History,
    pub net_tx_hist: History,
}

impl Metrics {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let host = HostInfo {
            hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
            os: System::name().unwrap_or_else(|| "unknown".into()),
            os_version: System::os_version().unwrap_or_else(|| "?".into()),
            kernel: System::kernel_version().unwrap_or_else(|| "?".into()),
            arch: System::cpu_arch(),
            cpu_brand: sys
                .cpus()
                .first()
                .map(|c| c.brand().trim().to_string())
                .unwrap_or_else(|| "unknown CPU".into()),
            physical_cores: sys.physical_core_count().unwrap_or(0),
            logical_cores: sys.cpus().len(),
        };

        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();

        let mut m = Self {
            sys,
            networks,
            disks,
            last_refresh: Instant::now(),
            host,
            cpu_global: 0.0,
            cores: Vec::new(),
            mem_total: 0,
            mem_used: 0,
            swap_total: 0,
            swap_used: 0,
            net_rx_rate: 0.0,
            net_tx_rate: 0.0,
            net_rx_total: 0,
            net_tx_total: 0,
            disk_read_rate: 0.0,
            disk_write_rate: 0.0,
            disks_list: Vec::new(),
            processes: Vec::new(),
            process_count: 0,
            cpu_hist: History::new(HISTORY_LEN),
            mem_hist: History::new(HISTORY_LEN),
            swap_hist: History::new(HISTORY_LEN),
            net_rx_hist: History::new(HISTORY_LEN),
            net_tx_hist: History::new(HISTORY_LEN),
        };
        m.refresh();
        m
    }

    /// Refresh every tracked subsystem and recompute derived values.
    pub fn refresh(&mut self) {
        let elapsed = self.last_refresh.elapsed().as_secs_f64().max(1e-3);
        self.last_refresh = Instant::now();

        // --- CPU ---
        self.sys.refresh_cpu_all();
        self.cpu_global = self.sys.global_cpu_usage() as f64;
        self.cores = self
            .sys
            .cpus()
            .iter()
            .map(|c| CoreInfo {
                usage: c.cpu_usage() as f64,
                freq_mhz: c.frequency(),
            })
            .collect();
        self.cpu_hist.push(self.cpu_global);

        // --- Memory ---
        self.sys.refresh_memory();
        self.mem_total = self.sys.total_memory();
        self.mem_used = self.sys.used_memory();
        self.swap_total = self.sys.total_swap();
        self.swap_used = self.sys.used_swap();
        self.mem_hist.push(self.mem_pct());
        self.swap_hist.push(self.swap_pct());

        // --- Network (received()/transmitted() are deltas since last refresh) ---
        self.networks.refresh(true);
        let mut rx = 0u64;
        let mut tx = 0u64;
        let mut rx_total = 0u64;
        let mut tx_total = 0u64;
        for (_iface, data) in self.networks.iter() {
            rx += data.received();
            tx += data.transmitted();
            rx_total += data.total_received();
            tx_total += data.total_transmitted();
        }
        self.net_rx_rate = rx as f64 / elapsed;
        self.net_tx_rate = tx as f64 / elapsed;
        self.net_rx_total = rx_total;
        self.net_tx_total = tx_total;
        // Store history in KiB/s so sparkline u64 values stay meaningful.
        self.net_rx_hist.push(self.net_rx_rate / 1024.0);
        self.net_tx_hist.push(self.net_tx_rate / 1024.0);

        // --- Disks (capacity) ---
        self.disks.refresh(true);
        self.disks_list = self
            .disks
            .iter()
            .map(|d| DiskInfo {
                mount: d.mount_point().to_string_lossy().to_string(),
                fs: d.file_system().to_string_lossy().to_string(),
                total: d.total_space(),
                available: d.available_space(),
                removable: d.is_removable(),
            })
            .collect();

        // --- Processes (also gives us disk I/O totals) ---
        self.sys
            .refresh_processes(ProcessesToUpdate::All, true);
        let mut read = 0u64;
        let mut written = 0u64;
        let mut procs: Vec<ProcInfo> = self
            .sys
            .processes()
            .iter()
            .map(|(&pid, p)| {
                let du = p.disk_usage();
                read += du.read_bytes;
                written += du.written_bytes;
                ProcInfo {
                    pid,
                    name: p.name().to_string_lossy().to_string(),
                    cpu: p.cpu_usage() as f64,
                    mem: p.memory(),
                    disk_read: du.total_read_bytes,
                    disk_written: du.total_written_bytes,
                    status: p.status().to_string(),
                    run_time: p.run_time(),
                }
            })
            .collect();
        self.process_count = procs.len();
        // Pre-sort by CPU desc; the UI may re-sort.
        procs.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
        self.processes = procs;
        self.disk_read_rate = read as f64 / elapsed;
        self.disk_write_rate = written as f64 / elapsed;
    }

    pub fn mem_pct(&self) -> f64 {
        if self.mem_total == 0 {
            0.0
        } else {
            self.mem_used as f64 / self.mem_total as f64 * 100.0
        }
    }

    pub fn swap_pct(&self) -> f64 {
        if self.swap_total == 0 {
            0.0
        } else {
            self.swap_used as f64 / self.swap_total as f64 * 100.0
        }
    }

    pub fn uptime(&self) -> u64 {
        System::uptime()
    }
}
