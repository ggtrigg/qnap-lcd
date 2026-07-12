mod config;
mod display;
mod buttons;
mod sysinfo;
mod ui;

use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let cfg = config::Config::load();

    let mut device = match display::Display::new() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Failed to open serial port: {}", e);
            return;
        }
    };

    if !device.init() {
        eprintln!("Failed to initialize LCD");
        return;
    }

    let mut ui = ui::UIManager::with_config(&cfg);

    let (row0, row1) = ui.current_page();
    device.write(0, row0).ok();
    device.write(1, row1).ok();
    device.enable().ok();

    let mut last_activity = Instant::now();
    const TIMEOUT_SECS: u64 = 300;

    loop {
        thread::sleep(Duration::from_millis(100));

        if last_activity.elapsed() > Duration::from_secs(TIMEOUT_SECS) {
            device.disable().ok();
            thread::sleep(Duration::from_millis(500));
        }

        let button = buttons::read_button(device.port_mut(), 1);

        if let Some(button_state) = button {
            last_activity = Instant::now();

            match button_state {
                buttons::ButtonState::Up => {
                    ui.previous_page();
                }
                buttons::ButtonState::Down | buttons::ButtonState::Both => {
                    ui.next_page();
                }
                _ => {}
            }

            let (row0, row1) = ui.current_page();
            device.write(0, row0).ok();
            device.write(1, row1).ok();
            device.enable().ok();
        }
    }
}
