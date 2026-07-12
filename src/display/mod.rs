use std::io::{self, Read, Write};
use std::time::Duration;

const SERIAL_PORT: &str = "/dev/ttyS1";
const BAUD_RATE: u32 = 1200;
const TIMEOUT: Duration = Duration::from_millis(100);

pub struct Display {
    port: Box<dyn serialport::SerialPort>,
}

impl Display {
    pub fn new() -> io::Result<Self> {
        let port = serialport::new(SERIAL_PORT, BAUD_RATE)
            .data_bits(serialport::DataBits::Eight)
            .flow_control(serialport::FlowControl::None)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .timeout(TIMEOUT)
            .open()?;
        
        Ok(Display { port })
    }

    pub fn init(&mut self) -> bool {
        let _ = self.port.write_all(b"M\0");
        let _ = self.port.flush();
        
        let mut buf = [0u8; 4];
        match self.port.read_exact(&mut buf) {
            Ok(()) => buf == [b'S', 0x01, 0x00, b'}'],
            Err(_) => false,
        }
    }

    pub fn write(&mut self, row: u8, text: &str) -> io::Result<()> {
        let mut initrow = [0u8; 4];
        initrow[0] = b'M';
        initrow[1] = 0x0c;
        initrow[2] = if row == 0 { 0x00 } else { 0x01 };
        initrow[3] = 0x10;
        
        let padded_text = text.to_string()
            .chars()
            .chain(std::iter::repeat(' '))
            .take(16)
            .collect::<String>();
        
        self.port.write_all(b"M^\x01")?;
        self.port.write_all(&initrow)?;
        self.port.write_all(padded_text.as_bytes())?;
        self.port.flush()
    }

    pub fn enable(&mut self) -> io::Result<()> {
        self.port.write_all(b"M^\x01\n")?;
        self.port.flush()
    }

    pub fn disable(&mut self) -> io::Result<()> {
        self.port.write_all(b"M^\0\n")?;
        self.port.flush()
    }

    pub fn port_mut(&mut self) -> &mut dyn serialport::SerialPort {
        &mut *self.port
    }
}
