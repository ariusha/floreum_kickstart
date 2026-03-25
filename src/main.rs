#![no_std]
#![no_main]
mod syscall;
mod debug;
mod abort;
use core::panic::PanicInfo;
use crate::abort::abort;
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
