use std::process::Command;

pub fn get_network_info() -> Vec<(String, String)> {
    let output = match Command::new("ip")
        .args(["-4", "-o", "addr", "show"])
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };

    let stdout = String::from_utf8_lossy(&output.stdout);

    stdout
        .lines()
        .filter_map(|line| parse_ip_line(line))
        .collect()
}

fn parse_ip_line(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 4 {
        return None;
    }
    let name = parts[1];
    if name == "lo" {
        return None;
    }
    let addr = parts[3].split('/').next()?;
    Some((name.to_string(), addr.to_string()))
}
