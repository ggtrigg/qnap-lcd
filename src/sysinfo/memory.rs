use std::fs;

pub fn get_memory_usage() -> (f64, f64) {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            let mem_total = s.lines()
                .find(|l| l.starts_with("MemTotal:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())?;
            
            let mem_available = s.lines()
                .find(|l| l.starts_with("MemAvailable:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())?;
            
            let swap_total = s.lines()
                .find(|l| l.starts_with("SwapTotal:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())?;
            
            let swap_free = s.lines()
                .find(|l| l.starts_with("SwapFree:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())?;

            Some((
                if mem_total > 0 {
                    ((mem_total - mem_available) as f64 / mem_total as f64) * 100.0
                } else {
                    0.0
                },
                if swap_total > 0 {
                    ((swap_total - swap_free) as f64 / swap_total as f64) * 100.0
                } else {
                    0.0
                }
            ))
        })
        .unwrap_or((0.0, 0.0))
}
