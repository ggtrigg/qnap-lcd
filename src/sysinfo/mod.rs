pub mod cpu;
pub mod disk;
pub mod memory;
pub mod network;

pub use cpu::{get_hostname, get_load_avg, get_boot_time};
pub use disk::get_disk_usage;
pub use memory::get_memory_usage;
pub use network::get_network_info;
