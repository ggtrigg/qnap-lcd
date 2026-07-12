use std::fs;

pub fn get_hostname() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

pub fn get_load_avg() -> f64 {
    fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1).unwrap_or("0.0").parse::<f64>().ok())
        .unwrap_or(0.0)
}

pub fn get_boot_time() -> String {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| {
            s.split_whitespace()
                .next()
                .and_then(|boot_secs| boot_secs.parse::<f64>().ok())
        })
        .map(|boot_seconds| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            
            let boot_time = now - boot_seconds as i64;
            
            if boot_time > 0 {
                let secs = boot_time as u64;
                let dt = chrono::DateTime::<chrono::Utc>::from_timestamp(secs as i64, 0);
                dt.map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
            } else {
                None
            }
        })
        .flatten()
        .unwrap_or_else(|| "unknown".to_string())
}
