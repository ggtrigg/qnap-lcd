pub mod cpu;
pub mod disk;
pub mod memory;
pub mod network;

use crate::config::Config;

pub use cpu::{get_hostname, get_load_avg, get_boot_time};
pub use memory::get_memory_usage;

pub fn get_disk_usage(config: &Config) -> Vec<(String, f64)> {
    disk::get_disk_usage(config.filesystem())
}

pub fn get_network_info(config: &Config) -> Vec<(String, String)> {
    network::get_network_info(config.network())
}
