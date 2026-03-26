#![no_std]
#![no_main]
mod abort;
mod debug;
mod syscall;
use crate::abort::abort;
use core::panic::PanicInfo;
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    debug!("{}", info);
    abort()
}
#[unsafe(export_name = "_start")]
fn _start() {
    debugln!("hello world from floreum!");
    abort()
}
