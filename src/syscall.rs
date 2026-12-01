//! Syscall numbers for the RustOS kernel.
//!
//! Re-exported from `rustos-syscall` (the single source of
//! truth, shared with the kernel, `rustos-libc`, and
//! `rustos-process` — Batch 12). The shell and later userspace
//! programs use them via the `syscall` instruction / `int 0x80`
//! trap the kernel defines. Keep this file a re-export: a second
//! definition here is how a drift silently breaks every
//! userspace program.

/// Syscall numbers, fds, and names — see `rustos-syscall`.
pub use rustos_syscall::{
    syscall_name, ALL_SYSCALLS, FD_STDERR, FD_STDIN, FD_STDOUT, SYS_CLOSE, SYS_EXIT,
    SYS_GETPID, SYS_MSG_RECV, SYS_MSG_SEND, SYS_MSG_TRY_RECV, SYS_OPEN, SYS_PING, SYS_READ,
    SYS_SPAWN, SYS_UPTIME, SYS_WAIT, SYS_WRITE, SYS_YIELD,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_distinct_and_named() {
        let nums = [SYS_READ, SYS_WRITE, SYS_OPEN, SYS_CLOSE, SYS_YIELD, SYS_EXIT];
        for (i, a) in nums.iter().enumerate() {
            for b in nums.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
        assert_eq!(syscall_name(SYS_READ), "read");
        assert_eq!(syscall_name(SYS_WRITE), "write");
        assert_eq!(syscall_name(SYS_OPEN), "open");
        assert_eq!(syscall_name(SYS_EXIT), "exit");
        assert_eq!(syscall_name(SYS_YIELD), "yield");
        assert_eq!(syscall_name(SYS_UPTIME), "uptime");
        assert_eq!(SYS_UPTIME, 1000);
        assert_eq!(syscall_name(999), "unknown");
        // Phase 7 (RISC-V port): ping takes the next slot.
        assert_eq!(SYS_PING, 1004);
        assert_eq!(syscall_name(SYS_PING), "ping");
        assert_eq!(ALL_SYSCALLS.len(), 14);
        assert_eq!(FD_STDOUT, 1);
    }
}
