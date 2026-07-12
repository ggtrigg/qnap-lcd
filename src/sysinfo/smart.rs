use std::process::Command;

pub struct SmartInfo {
    pub device: String,
    pub status: SmartStatus,
    pub temp_c: Option<u8>,
    pub reallocated: Option<u64>,
    pub pending: Option<u64>,
}

pub enum SmartStatus {
    Pass,
    Fail,
    Unknown,
}

pub fn get_smart_info(devices: &[String]) -> Vec<SmartInfo> {
    devices.iter().filter_map(|dev| check_disk(dev)).collect()
}

fn check_disk(dev: &str) -> Option<SmartInfo> {
    let status = health_status(dev)?;
    let attrs = attributes(dev).unwrap_or((None, None, None));

    Some(SmartInfo {
        device: short_name(dev),
        status,
        temp_c: attrs.0,
        reallocated: attrs.1,
        pending: attrs.2,
    })
}

fn short_name(dev: &str) -> String {
    dev.trim_start_matches("/dev/").to_string()
}

fn health_status(dev: &str) -> Option<SmartStatus> {
    let output = Command::new("smartctl").args(["-H", dev]).output().ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    if stdout.contains("PASSED") {
        Some(SmartStatus::Pass)
    } else if stdout.contains("FAILED") {
        Some(SmartStatus::Fail)
    } else {
        Some(SmartStatus::Unknown)
    }
}

fn attributes(dev: &str) -> Option<(Option<u8>, Option<u64>, Option<u64>)> {
    let output = Command::new("smartctl").args(["-A", dev]).output().ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut temp = None;
    let mut realloc = None;
    let mut pending = None;

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 10 {
            continue;
        }
        match parts[1] {
            "Reallocated_Sector_Ct" => realloc = parts[9].parse::<u64>().ok(),
            "Temperature_Celsius" => temp = parts[9].parse::<u8>().ok(),
            "Current_Pending_Sector" => pending = parts[9].parse::<u64>().ok(),
            _ => {}
        }
    }

    Some((temp, realloc, pending))
}
