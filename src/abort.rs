use crate::syscall::syscall;
pub fn abort() -> ! {
    unsafe {
        syscall(0, 0, 0, 0, 0, 0);
    }
    unreachable!()
}