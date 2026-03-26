use crate::syscall::syscall;
pub fn abort() -> ! {
    loop {
        unsafe {
            syscall(0, 0, 0, 0, 0, 0);
        }
    }
}
