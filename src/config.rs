use std::fs;

const CONFIG_PATH: &str = "/etc/qnap-lcd.conf";

pub struct Config {
    filesystem: Vec<String>,
    network: Vec<String>,
    smart: Vec<String>,
}

impl Config {
    pub fn load() -> Self {
        let content = match fs::read_to_string(CONFIG_PATH) {
            Ok(c) => c,
            Err(_) => return Config::defaults(),
        };

        Self::parse(&content)
    }

    fn parse(content: &str) -> Self {
        let mut filesystem: Vec<String> = Vec::new();
        let mut network: Vec<String> = Vec::new();
        let mut smart: Vec<String> = Vec::new();
        let mut current_section: Option<&str> = None;

        for line in content.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if line.starts_with('[') && line.ends_with(']') {
                current_section = Some(&line[1..line.len() - 1]);
                continue;
            }

            match current_section {
                Some("filesystem") => filesystem.push(line.to_string()),
                Some("network") => network.push(line.to_string()),
                Some("smart") => smart.push(line.to_string()),
                _ => {}
            }
        }

        if filesystem.is_empty() {
            filesystem = default_filesystem_patterns();
        }
        if network.is_empty() {
            network = default_network_patterns();
        }

        Config { filesystem, network, smart }
    }

    pub fn defaults() -> Self {
        Config {
            filesystem: default_filesystem_patterns(),
            network: default_network_patterns(),
            smart: Vec::new(),
        }
    }

    pub fn filesystem(&self) -> &[String] {
        &self.filesystem
    }

    pub fn network(&self) -> &[String] {
        &self.network
    }

    pub fn smart(&self) -> &[String] {
        &self.smart
    }

}

fn default_filesystem_patterns() -> Vec<String> {
    vec!["/dev/sd*".into(), "/dev/md*".into()]
}

fn default_network_patterns() -> Vec<String> {
    vec!["eth*".into(), "enp*".into(), "bond*".into()]
}
