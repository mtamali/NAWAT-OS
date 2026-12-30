//! Real Linux System Telemetry — System Dimension for NAWAT OS.
//!
//! Reads real data directly from `/proc`, `/sys`, `df`, and `nvidia-smi` (if present).
//! Works unprivileged on both the host workstation and inside the QEMU Linux 7.4 VM.

use crate::memory::escape_json;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct MemoryStats {
    pub total_mb: u64,
    pub free_mb: u64,
    pub available_mb: u64,
    pub buffers_mb: u64,
    pub cached_mb: u64,
    pub swap_total_mb: u64,
    pub swap_free_mb: u64,
}

#[derive(Debug, Clone)]
pub struct GpuStats {
    pub name: String,
    pub vram_total_mb: u64,
    pub vram_used_mb: u64,
    pub driver: String,
}

#[derive(Debug, Clone)]
pub struct FilesystemEntry {
    pub device: String,
    pub fstype: String,
    pub size: String,
    pub used: String,
    pub avail: String,
    pub use_pct: String,
    pub mount: String,
}

#[derive(Debug, Clone)]
pub struct NetInterface {
    pub name: String,
    pub state: String,
    pub mac: String,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub hostname: String,
    pub kernel: String,
    pub arch: String,
    pub cpu_model: String,
    pub cpu_cores: usize,
    pub uptime_s: u64,
    pub load_avg: String,
    pub memory: MemoryStats,
    pub gpu: Option<GpuStats>,
    pub filesystems: Vec<FilesystemEntry>,
    pub interfaces: Vec<NetInterface>,
    pub usb_devices: Vec<String>,
    pub pci_devices: Vec<String>,
    pub loaded_modules: Vec<String>,
    pub module_count: usize,
}

fn parse_kb(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
        / 1024
}

pub fn read_memory() -> MemoryStats {
    let mut m = MemoryStats::default();
    if let Ok(content) = fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if line.starts_with("MemTotal:") {
                m.total_mb = parse_kb(line);
            } else if line.starts_with("MemFree:") {
                m.free_mb = parse_kb(line);
            } else if line.starts_with("MemAvailable:") {
                m.available_mb = parse_kb(line);
            } else if line.starts_with("Buffers:") {
                m.buffers_mb = parse_kb(line);
            } else if line.starts_with("Cached:") {
                m.cached_mb = parse_kb(line);
            } else if line.starts_with("SwapTotal:") {
                m.swap_total_mb = parse_kb(line);
            } else if line.starts_with("SwapFree:") {
                m.swap_free_mb = parse_kb(line);
            }
        }
    }
    m
}

pub fn read_cpu() -> (String, usize) {
    let mut model = "unknown".to_string();
    let mut cores = 0usize;
    if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if line.starts_with("processor") {
                cores += 1;
            } else if model == "unknown" && line.starts_with("model name") {
                if let Some(val) = line.split(':').nth(1) {
                    model = val.trim().to_string();
                }
            }
        }
    }
    if cores == 0 {
        cores = 1;
    }
    (model, cores)
}

pub fn read_gpu() -> Option<GpuStats> {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total,memory.used,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .to_string();
    let mut parts = line.split(',').map(|s| s.trim());
    Some(GpuStats {
        name: parts.next()?.to_string(),
        vram_total_mb: parts.next()?.parse().ok()?,
        vram_used_mb: parts.next()?.parse().ok()?,
        driver: parts.next().unwrap_or("unknown").to_string(),
    })
}

pub fn read_filesystems() -> Vec<FilesystemEntry> {
    let mut list = Vec::new();
    let Ok(out) = Command::new("df")
        .args(["-h", "-T", "-x", "tmpfs", "-x", "devtmpfs", "-x", "squashfs"])
        .output()
    else {
        return list;
    };
    for line in String::from_utf8_lossy(&out.stdout).lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 7 {
            list.push(FilesystemEntry {
                device: cols[0].to_string(),
                fstype: cols[1].to_string(),
                size: cols[2].to_string(),
                used: cols[3].to_string(),
                avail: cols[4].to_string(),
                use_pct: cols[5].to_string(),
                mount: cols[6].to_string(),
            });
        }
    }
    list
}

pub fn read_interfaces() -> Vec<NetInterface> {
    let mut list = Vec::new();
    let Ok(entries) = fs::read_dir(Path::new("/sys/class/net")) else {
        return list;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let state = fs::read_to_string(entry.path().join("operstate"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "unknown".into());
        let mac = fs::read_to_string(entry.path().join("address"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "n/a".into());
        list.push(NetInterface { name, state, mac });
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

fn read_cmd_lines(cmd: &str, limit: usize) -> Vec<String> {
    let Ok(out) = Command::new(cmd).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .take(limit)
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn read_modules(limit: usize) -> (Vec<String>, usize) {
    let Ok(content) = fs::read_to_string("/proc/modules") else {
        return (Vec::new(), 0);
    };
    let all: Vec<String> = content
        .lines()
        .filter_map(|l| l.split_whitespace().next().map(|s| s.to_string()))
        .collect();
    let count = all.len();
    (all.into_iter().take(limit).collect(), count)
}

pub fn collect_snapshot() -> SystemSnapshot {
    let hostname = fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "nawat-os".into());
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    let uptime_s = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.split('.').next()?.parse().ok())
        .unwrap_or(0);
    let load_avg = fs::read_to_string("/proc/loadavg")
        .map(|s| s.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
        .unwrap_or_else(|_| "n/a".into());
    let (cpu_model, cpu_cores) = read_cpu();
    let (loaded_modules, module_count) = read_modules(16);

    SystemSnapshot {
        hostname,
        kernel,
        arch: std::env::consts::ARCH.to_string(),
        cpu_model,
        cpu_cores,
        uptime_s,
        load_avg,
        memory: read_memory(),
        gpu: read_gpu(),
        filesystems: read_filesystems(),
        interfaces: read_interfaces(),
        usb_devices: read_cmd_lines("lsusb", 12),
        pci_devices: read_cmd_lines("lspci", 12),
        loaded_modules,
        module_count,
    }
}

impl SystemSnapshot {
    pub fn to_summary_text(&self) -> String {
        let used_mb = self.memory.total_mb.saturating_sub(self.memory.available_mb);
        let swap_used = self
            .memory
            .swap_total_mb
            .saturating_sub(self.memory.swap_free_mb);
        let gpu_line = match &self.gpu {
            Some(g) => format!(
                "{} | VRAM {}/{} MB (driver {})",
                g.name, g.vram_used_mb, g.vram_total_mb, g.driver
            ),
            None => "N/A (no NVIDIA GPU detected)".into(),
        };
        let ifaces = self
            .interfaces
            .iter()
            .map(|i| format!("{}({})", i.name, i.state))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Host: {} | Kernel: {} ({}) | CPU: {} ({} cores) | Load: {}\n\
             Memory: {}/{} MB used | Cache: {} MB | Buffers: {} MB | Swap: {}/{} MB\n\
             GPU/VRAM: {}\n\
             Filesystems: {} mounted | Interfaces: {}\n\
             Devices: {} PCI, {} USB | Drivers/Modules: {} loaded",
            self.hostname,
            self.kernel,
            self.arch,
            self.cpu_model,
            self.cpu_cores,
            self.load_avg,
            used_mb,
            self.memory.total_mb,
            self.memory.cached_mb,
            self.memory.buffers_mb,
            swap_used,
            self.memory.swap_total_mb,
            gpu_line,
            self.filesystems.len(),
            ifaces,
            self.pci_devices.len(),
            self.usb_devices.len(),
            self.module_count
        )
    }

    pub fn to_json(&self) -> String {
        let gpu_json = match &self.gpu {
            Some(g) => format!(
                r#"{{"name":"{}","vram_total_mb":{},"vram_used_mb":{},"driver":"{}"}}"#,
                escape_json(&g.name),
                g.vram_total_mb,
                g.vram_used_mb,
                escape_json(&g.driver)
            ),
            None => "null".to_string(),
        };
        let fs_json = self
            .filesystems
            .iter()
            .map(|f| {
                format!(
                    r#"{{"device":"{}","fstype":"{}","size":"{}","used":"{}","avail":"{}","use_pct":"{}","mount":"{}"}}"#,
                    escape_json(&f.device),
                    escape_json(&f.fstype),
                    escape_json(&f.size),
                    escape_json(&f.used),
                    escape_json(&f.avail),
                    escape_json(&f.use_pct),
                    escape_json(&f.mount)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let if_json = self
            .interfaces
            .iter()
            .map(|i| {
                format!(
                    r#"{{"name":"{}","state":"{}","mac":"{}"}}"#,
                    escape_json(&i.name),
                    escape_json(&i.state),
                    escape_json(&i.mac)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let str_arr = |items: &[String]| -> String {
            let inner = items
                .iter()
                .map(|s| format!(r#""{}""#, escape_json(s)))
                .collect::<Vec<_>>()
                .join(",");
            format!("[{inner}]")
        };

        format!(
            r#"{{"hostname":"{}","kernel":"{}","arch":"{}","cpu_model":"{}","cpu_cores":{},"uptime_s":{},"load_avg":"{}","memory":{{"total_mb":{},"free_mb":{},"available_mb":{},"buffers_mb":{},"cached_mb":{},"swap_total_mb":{},"swap_free_mb":{}}},"gpu":{},"filesystems":[{}],"interfaces":[{}],"usb_devices":{},"pci_devices":{},"loaded_modules":{},"module_count":{}}}"#,
            escape_json(&self.hostname),
            escape_json(&self.kernel),
            escape_json(&self.arch),
            escape_json(&self.cpu_model),
            self.cpu_cores,
            self.uptime_s,
            escape_json(&self.load_avg),
            self.memory.total_mb,
            self.memory.free_mb,
            self.memory.available_mb,
            self.memory.buffers_mb,
            self.memory.cached_mb,
            self.memory.swap_total_mb,
            self.memory.swap_free_mb,
            gpu_json,
            fs_json,
            if_json,
            str_arr(&self.usb_devices),
            str_arr(&self.pci_devices),
            str_arr(&self.loaded_modules),
            self.module_count
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_real_linux_snapshot() {
        let snap = collect_snapshot();
        assert!(snap.memory.total_mb > 0);
        assert!(snap.cpu_cores >= 1);
        assert!(!snap.kernel.is_empty());
        let json = snap.to_json();
        assert!(json.contains("\"memory\""));
        assert!(json.contains("\"filesystems\""));
        assert!(json.contains("\"interfaces\""));
        assert!(json.contains("\"loaded_modules\""));
    }
}
