use crate::syscall::syscall;
use core::fmt;
pub fn write(args: fmt::Arguments) {
    let as_str = args.as_str().unwrap();
    unsafe {
        syscall(
            1024,
            (as_str.as_ptr() as usize).try_into().unwrap(),
            as_str.len().try_into().unwrap(),
            0,
            0,
            0,
        )
    };
}
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => ($crate::debug::write(format_args!($($arg)*)));
}
#[macro_export]
macro_rules! debugln {
    () => (print!("\n"));
    ($($arg:tt)*) => (crate::debug!("{}\n", format_args!($($arg)*)));
}
