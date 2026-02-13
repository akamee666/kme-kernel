#[macro_export]
macro_rules! println {
    () => {
        // if we receive no args, we just send the new line
        $crate::print!("\n");
    };
    ($fmt:expr) => {
        // if we receive arguments, we send the arguments concatted with a new line
        $crate::print!(concat!($fmt, "\n"));
    };

    ($fmt:expr, $($arg:tt)*) => {
        $crate::print!(concat!($fmt, "\n"), $($arg)*)
    };
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        // this is def not ideal but who cares
        let mut writer = $crate::serial::SerialPort::new();
        write!(writer, $($arg)*).expect("Failed to print to serial");
    };
}
