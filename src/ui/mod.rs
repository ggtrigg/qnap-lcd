use crate::{config::Config, sysinfo};

pub struct PageInfo {
    pub row0: String,
    pub row1: String,
}

impl PageInfo {
    fn new(row0: &str, row1: &str) -> Self {
        PageInfo {
            row0: row0.to_string(),
            row1: row1.to_string(),
        }
    }
}

pub struct UIManager {
    pages: Vec<PageInfo>,
    current_index: usize,
}

impl UIManager {
    pub fn with_config(config: &Config) -> Self {
        let mut pages = vec![
            Self::create_hostname_page(),
            Self::create_boot_time_page(),
            Self::create_memory_page(),
        ];

        for info in sysinfo::get_smart_info(config) {
            let status_label = match info.status {
                sysinfo::smart::SmartStatus::Pass => "OK",
                sysinfo::smart::SmartStatus::Fail => "BAD",
                sysinfo::smart::SmartStatus::Unknown => "?",
            };

            let temp_str = info
                .temp_c
                .map(|t| format!("{}C", t))
                .unwrap_or_default();

            let row0 = if temp_str.is_empty() {
                format!("{} {}", info.device, status_label)
            } else {
                format!("{} {} {}", info.device, status_label, temp_str)
            };

            let r_str = info.reallocated.map(|v| format!("R:{}", v));
            let p_str = info.pending.map(|v| format!("P:{}", v));

            let row1 = match (r_str, p_str) {
                (Some(r), Some(p)) => format!("{} {}", r, p),
                (Some(r), None) => r,
                (None, Some(p)) => p,
                (None, None) => String::new(),
            };

            pages.push(PageInfo::new(&row0, &row1));
        }

        for (mount, usage) in sysinfo::get_disk_usage(config) {
            let row0 = format!("Usage {}", mount);
            let row1 = format!("{:.0}%", usage);
            pages.push(PageInfo::new(&row0, &row1));
        }

        for (iface, ip) in sysinfo::get_network_info(config) {
            pages.push(PageInfo::new(&iface, &ip));
        }

        UIManager {
            pages,
            current_index: 0,
        }
    }

    fn create_hostname_page() -> PageInfo {
        let hostname = sysinfo::get_hostname();
        let load_avg = sysinfo::get_load_avg();
        PageInfo::new(&hostname, &format!("Load(5m): {:.2}", load_avg))
    }

    fn create_boot_time_page() -> PageInfo {
        let boot_time = sysinfo::get_boot_time();
        PageInfo::new("Last boot:", &boot_time)
    }

    fn create_memory_page() -> PageInfo {
        let (ram_pct, swap_pct) = sysinfo::get_memory_usage();
        PageInfo::new(
            &format!("Mem: {:.0}%", ram_pct),
            &format!("Swap: {:.0}%", swap_pct),
        )
    }

    pub fn current_page(&self) -> (&str, &str) {
        let page = &self.pages[self.current_index];
        (page.row0.as_str(), page.row1.as_str())
    }

    pub fn next_page(&mut self) {
        self.current_index = (self.current_index + 1) % self.pages.len();
    }

    pub fn previous_page(&mut self) {
        if self.current_index > 0 {
            self.current_index -= 1;
        } else {
            self.current_index = self.pages.len() - 1;
        }
    }
}
