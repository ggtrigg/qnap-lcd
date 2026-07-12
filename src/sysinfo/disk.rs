use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub fn get_disk_usage(patterns: &[String]) -> Vec<(String, f64)> {
    fs::read_to_string("/proc/mounts")
        .ok()
        .map(|s| {
            s.lines()
                .filter_map(|line| {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() < 4 {
                        return None;
                    }

                    let device = parts[0];
                    let mountpoint = parts[1];

                    if !matches_any(device, patterns) && !matches_any(mountpoint, patterns) {
                        return None;
                    }

                    let usage = filesystem_usage(mountpoint)?;
                    Some((mountpoint.to_string(), usage))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn matches_any(name: &str, patterns: &[String]) -> bool {
    patterns
        .iter()
        .any(|p| {
            if let Some(prefix) = p.strip_suffix('*') {
                name.starts_with(prefix)
            } else {
                name == p
            }
        })
}

fn filesystem_usage(mountpoint: &str) -> Option<f64> {
    let path = CString::new(Path::new(mountpoint).as_os_str().as_bytes()).ok()?;

    let mut buf: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut buf) } != 0 {
        return None;
    }

    let total = (buf.f_blocks as u64).saturating_mul(buf.f_frsize as u64);
    let avail = (buf.f_bavail as u64).saturating_mul(buf.f_frsize as u64);

    if total > 0 {
        Some(((total - avail) as f64 / total as f64) * 100.0)
    } else {
        None
    }
}
