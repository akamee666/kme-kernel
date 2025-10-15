use core::{
    arch::asm,
    fmt::{self},
};

const THR_EMPTY: u8 = 1 << 5;

pub struct SerialPort {
    port: u16,
}

impl SerialPort {
    pub fn new() -> SerialPort {
        let serial = SerialPort { port: 0x3f8 };
        outb(serial.port + 3, 1 << 7); // set DLAB to change baud rate
        outb(serial.port + 0, 0x03); // lo byte
        outb(serial.port + 1, 0x00); // hi byte
        outb(serial.port + 3, 0x03); // clear bit and restore 8N1
        outb(serial.port + 2, 0xC7); // enable fifo, clear it and transmiter.
        outb(serial.port + 4, 0x1E); // enable loopback to test serial chip

        // testing serial chip by sending 0xFF
        outb(serial.port + 0, 0xFF);
        assert_eq!(inb(serial.port + 0), 0xFF);

        outb(serial.port + 4, 0x03); // enable DTR (Data terminal ready), RTS (Request to send) and disable loopback.
        serial
    }

    pub fn write(&self, byte: u8) {
        // wait until thr empty
        while self.is_empty() == true {}
        outb(self.port, byte);
    }

    pub fn read(&self) -> u8 {
        while inb(self.port + 5) & 1 == 0 {}
        return inb(self.port);
    }

    pub fn is_empty(&self) -> bool {
        return inb(self.port + 5) & THR_EMPTY == 0;
    }
}

fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        );
    }
}

fn inb(port: u16) -> u8 {
    let ret;
    unsafe {
        asm!(
        "in al, dx",
        in("dx") port,
        out("al") ret,
        );
    }
    ret
}

impl fmt::Write for SerialPort {
    fn write_str(&mut self, s: &str) -> Result<(), core::fmt::Error> {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.write(b'\r');
            }
            self.write(byte);
        }
        Ok(())
    }
}
