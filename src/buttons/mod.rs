use std::time::{Duration, Instant};

pub fn read_button(port: &mut dyn serialport::SerialPort, timeout_secs: u64) -> Option<ButtonState> {
    let start = Instant::now();
    
    loop {
        if start.elapsed() > Duration::from_secs(timeout_secs) {
            return None;
        }

        match port.bytes_to_read() {
            Ok(bytes) => {
                if bytes >= 8 {
                    let mut buf = [0u8; 8];
                    if port.read_exact(&mut buf).is_ok() {
                        return Some(parse_button(&buf));
                    }
                }
            }
            Err(_) => return None,
        }

        std::thread::sleep(Duration::from_millis(10));
    }
}

fn parse_button(data: &[u8; 8]) -> ButtonState {
    const DOWN_KEYCODES: [[u8; 8]; 3] = [
        [b'S', 0x05, 0x00, 0x02, b'S', 0x05, 0x00, 0x00],
        [b'S', 0x05, 0x00, 0x00, b'S', 0x05, 0x00, 0x02],
        [b'S', 0x05, 0x00, 0x02, b'S', 0x05, 0x00, 0x00],
    ];

    const UP_KEYCODES: [[u8; 8]; 3] = [
        [b'S', 0x05, 0x00, 0x01, b'S', 0x05, 0x00, 0x00],
        [b'S', 0x05, 0x00, 0x00, b'S', 0x05, 0x00, 0x01],
        [b'S', 0x05, 0x00, 0x01, b'S', 0x05, 0x00, 0x00],
    ];

    const BOTH_KEYCODES: [[u8; 8]; 3] = [
        [b'S', 0x05, 0x00, 0x01, b'S', 0x05, 0x00, 0x03],
        [b'S', 0x05, 0x00, 0x02, b'S', 0x05, 0x00, 0x03],
        [b'S', 0x05, 0x00, 0x03, b'S', 0x05, 0x00, 0x00],
    ];

    if DOWN_KEYCODES.contains(data) {
        ButtonState::Down
    } else if UP_KEYCODES.contains(data) {
        ButtonState::Up
    } else if BOTH_KEYCODES.contains(data) {
        ButtonState::Both
    } else {
        ButtonState::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ButtonState {
    Up,
    Down,
    Both,
    Unknown,
}
