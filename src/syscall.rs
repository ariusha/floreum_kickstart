use core::arch::asm;
pub unsafe fn syscall(
    rax: u64,
    rdi: u64,
    rsi: u64,
    rdx: u64,
    r10: u64,
    r8: u64,
) -> (u64, u64, u64, u64, u64, u64) {
    let out_rax: u64;
    let out_rdi: u64;
    let out_rsi: u64;
    let out_rdx: u64;
    let out_r10: u64;
    let out_r8: u64;
    unsafe {
        asm!(
            "syscall",
            in("rax") rax,
            in("rdi") rdi,
            in("rsi") rsi,
            in("rdx") rdx,
            in("r10") r10,
            in("r8")  r8,
            lateout("rax") out_rax,
            lateout("rdi") out_rdi,
            lateout("rsi") out_rsi,
            lateout("rdx") out_rdx,
            lateout("r10") out_r10,
            lateout("r8")  out_r8,
            out("rcx") _,
            out("r11") _,
        )
    };
    (out_rax, out_rdi, out_rsi, out_rdx, out_r10, out_r8)
}
