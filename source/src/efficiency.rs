use serde::Serialize;
use std::process::Command;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct HardwareInfo {
    pub cpu_brand: String,
    pub cpu_cores: u32,
    pub ram_total_gb: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemStats {
    pub cpu_brand: String,
    pub cpu_cores: u32,
    pub ram_total_gb: f32,
    pub ram_used_pct: u8,
    pub cpu_load_pct: u8,
    pub on_battery: bool,
    pub battery_pct: Option<u8>,
    pub effective_mode: String,
    pub sleep_timeout_secs: u64,
    pub active_tabs: usize,
    pub sleeping_tabs: usize,
}

static HW_CACHE: OnceLock<HardwareInfo> = OnceLock::new();

pub fn hardware_info() -> &'static HardwareInfo {
    HW_CACHE.get_or_init(detect_hardware)
}

#[cfg(target_os = "macos")]
fn detect_hardware() -> HardwareInfo {
    let cpu_cores = Command::new("sysctl")
        .args(["-n", "hw.ncpu"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().ok())
        .unwrap_or(4)
        .max(1);

    let cpu_brand = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Apple Silicon / Mac".to_string());

    let ram_bytes = Command::new("sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok())
        .unwrap_or(8 * 1024 * 1024 * 1024);

    HardwareInfo {
        cpu_brand,
        cpu_cores,
        ram_total_gb: (ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0) * 10.0).round() / 10.0,
    }
}

#[cfg(target_os = "linux")]
fn detect_hardware() -> HardwareInfo {
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(4);
    let mut cpu_brand = "Linux CPU".to_string();
    if let Ok(raw) = std::fs::read_to_string("/proc/cpuinfo") {
        for line in raw.lines() {
            if let Some(rest) = line.strip_prefix("model name") {
                if let Some(name) = rest.split(':').nth(1) {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        cpu_brand = trimmed.to_string();
                        break;
                    }
                }
            }
        }
    }
    let mut ram_kb: u64 = 8 * 1024 * 1024;
    if let Ok(raw) = std::fs::read_to_string("/proc/meminfo") {
        for line in raw.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                if let Some(num) = rest.split_whitespace().next() {
                    if let Ok(v) = num.parse::<u64>() {
                        ram_kb = v;
                        break;
                    }
                }
            }
        }
    }
    HardwareInfo {
        cpu_brand,
        cpu_cores,
        ram_total_gb: (ram_kb as f32 / (1024.0 * 1024.0) * 10.0).round() / 10.0,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn detect_hardware() -> HardwareInfo {
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(4)
        .max(1);
    let mut cpu_brand = "Windows PC".to_string();
    let mut ram_total_gb = 8.0_f32;
    if let Ok(out) = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "$c=(Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Name); $r=(Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue | Select-Object -ExpandProperty TotalPhysicalMemory); Write-Output ($c + '|' + $r)",
        ])
        .output()
    {
        let raw = String::from_utf8_lossy(&out.stdout);
        if let Some((name, mem)) = raw.trim().split_once('|') {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                cpu_brand = trimmed.to_string();
            }
            if let Ok(bytes) = mem.trim().parse::<u64>() {
                if bytes > 0 {
                    ram_total_gb = (bytes as f32 / (1024.0 * 1024.0 * 1024.0) * 10.0).round() / 10.0;
                }
            }
        }
    }
    HardwareInfo {
        cpu_brand,
        cpu_cores,
        ram_total_gb,
    }
}

#[cfg(target_os = "macos")]
fn sample_ram_and_cpu(cores: u32) -> (u8, u8) {
    // RAM usage from vm_stat
    let ram_pct = Command::new("vm_stat")
        .output()
        .ok()
        .map(|o| {
            let txt = String::from_utf8_lossy(&o.stdout);
            let mut page_size: u64 = 4096;
            let mut active: u64 = 0;
            let mut wired: u64 = 0;
            let mut compressed: u64 = 0;
            let mut inactive: u64 = 0;
            let mut free: u64 = 0;
            let mut speculative: u64 = 0;
            for line in txt.lines() {
                if line.contains("page size of") {
                    if let Some(n) = line
                        .split_whitespace()
                        .find(|w| w.chars().all(|c| c.is_ascii_digit()))
                    {
                        if let Ok(ps) = n.parse::<u64>() {
                            page_size = ps;
                        }
                    }
                    continue;
                }
                let val = line
                    .split(':')
                    .nth(1)
                    .map(|s| s.trim().trim_end_matches('.'))
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0);
                if line.starts_with("Pages active") {
                    active = val;
                } else if line.starts_with("Pages wired down") {
                    wired = val;
                } else if line.starts_with("Pages occupied by compressor") {
                    compressed = val;
                } else if line.starts_with("Pages inactive") {
                    inactive = val;
                } else if line.starts_with("Pages free") {
                    free = val;
                } else if line.starts_with("Pages speculative") {
                    speculative = val;
                }
            }
            let used = (active + wired + compressed).saturating_mul(page_size);
            let total = (active + wired + compressed + inactive + free + speculative)
                .saturating_mul(page_size);
            if total > 0 {
                ((used as f64 / total as f64) * 100.0).round().clamp(1.0, 99.0) as u8
            } else {
                50
            }
        })
        .unwrap_or(50);

    // 1-minute load avg scaled by core count
    let cpu_pct = Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .ok()
        .and_then(|o| {
            let txt = String::from_utf8_lossy(&o.stdout);
            let trimmed = txt.trim().trim_matches(|c| c == '{' || c == '}');
            trimmed.split_whitespace().next()?.parse::<f32>().ok()
        })
        .map(|load| ((load / cores.max(1) as f32) * 100.0).round().clamp(1.0, 100.0) as u8)
        .unwrap_or(15);

    (ram_pct, cpu_pct)
}

#[cfg(target_os = "linux")]
fn sample_ram_and_cpu(cores: u32) -> (u8, u8) {
    let mut mem_total = 0u64;
    let mut mem_avail = 0u64;
    if let Ok(raw) = std::fs::read_to_string("/proc/meminfo") {
        for line in raw.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                mem_total = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                mem_avail = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
            }
        }
    }
    let ram_pct = if mem_total > 0 {
        (((mem_total.saturating_sub(mem_avail)) as f64 / mem_total as f64) * 100.0)
            .round()
            .clamp(1.0, 99.0) as u8
    } else {
        50
    };
    let cpu_pct = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|raw| raw.split_whitespace().next()?.parse::<f32>().ok())
        .map(|load| ((load / cores.max(1) as f32) * 100.0).round().clamp(1.0, 100.0) as u8)
        .unwrap_or(15);
    (ram_pct, cpu_pct)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn sample_ram_and_cpu(_cores: u32) -> (u8, u8) {
    if let Ok(out) = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "$os=Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue; $cpu=(Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Measure-Object -Property LoadPercentage -Average).Average; $ram=if($os -and $os.TotalVisibleMemorySize -gt 0){[math]::Round((($os.TotalVisibleMemorySize-$os.FreePhysicalMemory)/$os.TotalVisibleMemorySize)*100)}else{50}; $cpup=if($null -ne $cpu){[math]::Round($cpu)}else{15}; Write-Output ($ram.ToString() + '|' + $cpup.ToString())",
        ])
        .output()
    {
        let raw = String::from_utf8_lossy(&out.stdout);
        if let Some((r, c)) = raw.trim().split_once('|') {
            let ram_pct = r.trim().parse::<f64>().unwrap_or(50.0).round().clamp(1.0, 99.0) as u8;
            let cpu_pct = c.trim().parse::<f64>().unwrap_or(15.0).round().clamp(1.0, 100.0) as u8;
            return (ram_pct, cpu_pct);
        }
    }
    (50, 15)
}

#[cfg(target_os = "macos")]
fn sample_power() -> (bool, Option<u8>) {
    let out = Command::new("pmset").args(["-g", "batt"]).output().ok();
    let Some(o) = out else {
        return (false, None);
    };
    let txt = String::from_utf8_lossy(&o.stdout);
    let on_battery = txt.contains("Battery Power");
    let pct = txt
        .split_whitespace()
        .find(|w| w.contains('%'))
        .and_then(|w| w.trim_end_matches(';').trim_end_matches('%').parse::<u8>().ok());
    (on_battery, pct)
}

#[cfg(target_os = "linux")]
fn sample_power() -> (bool, Option<u8>) {
    let base = std::path::Path::new("/sys/class/power_supply");
    if let Ok(entries) = std::fs::read_dir(base) {
        for e in entries.flatten() {
            let p = e.path();
            if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("BAT")) {
                let status = std::fs::read_to_string(p.join("status")).unwrap_or_default();
                let cap = std::fs::read_to_string(p.join("capacity"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u8>().ok());
                return (status.trim().eq_ignore_ascii_case("Discharging"), cap);
            }
        }
    }
    (false, None)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn sample_power() -> (bool, Option<u8>) {
    if let Ok(out) = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "$b=Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1; if($b){ Write-Output ($b.BatteryStatus.ToString() + '|' + $b.EstimatedChargeRemaining.ToString()) }",
        ])
        .output()
    {
        let raw = String::from_utf8_lossy(&out.stdout);
        if let Some((st, cap)) = raw.trim().split_once('|') {
            let on_battery = st.trim() == "1";
            let pct = cap.trim().parse::<u8>().ok().map(|p| p.min(100));
            return (on_battery, pct);
        }
    }
    (false, None)
}

pub fn sample_live_stats(
    mode: &str,
    auto_sleep_tabs: bool,
    active_tabs: usize,
    sleeping_tabs: usize,
) -> SystemStats {
    let hw = hardware_info();
    let (ram_used_pct, cpu_load_pct) = sample_ram_and_cpu(hw.cpu_cores);
    let (on_battery, battery_pct) = sample_power();

    let (effective_mode, raw_timeout) = match mode {
        "performance" => ("Performance", 0u64),
        "battery" => ("Eco / Battery", 180u64),
        "ultra" => ("Ultra Saver", 60u64),
        _ => {
            if ram_used_pct >= 80
                || (on_battery && battery_pct.unwrap_or(100) <= 25)
                || cpu_load_pct >= 85
            {
                ("Ultra Saver (Auto)", 120u64)
            } else if on_battery || ram_used_pct >= 65 || cpu_load_pct >= 65 {
                ("Eco Saver (Auto)", 300u64)
            } else {
                ("Balanced (Auto)", 900u64)
            }
        }
    };

    SystemStats {
        cpu_brand: hw.cpu_brand.clone(),
        cpu_cores: hw.cpu_cores,
        ram_total_gb: hw.ram_total_gb,
        ram_used_pct,
        cpu_load_pct,
        on_battery,
        battery_pct,
        effective_mode: effective_mode.to_string(),
        sleep_timeout_secs: if auto_sleep_tabs { raw_timeout } else { 0 },
        active_tabs,
        sleeping_tabs,
    }
}
