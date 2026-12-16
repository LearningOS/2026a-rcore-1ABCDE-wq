//! Process management syscalls
use crate::{
    mm::{translated_byte_buffer, PageTable, VirtAddr, PTEFlags},
    task::{
        change_program_brk, current_mmap, current_munmap, current_task_syscall_count,
        current_user_token, exit_current_and_run_next, suspend_current_and_run_next,
    },
    timer::get_time_us,
};

#[repr(C)]
#[derive(Debug)]
pub struct TimeVal {
    pub sec: usize,
    pub usec: usize,
}

/// Check that `[addr, addr + len)` lies in user space and every page is mapped
/// with the required permission.
fn user_range_ok(token: usize, addr: usize, len: usize, write: bool) -> bool {
    if len == 0 {
        return true;
    }
    let limit = 1usize << 38;
    if addr == 0 || addr >= limit {
        return false;
    }
    let end = match addr.checked_add(len) {
        Some(end) => end,
        None => return false,
    };
    if end > limit {
        return false;
    }
    let page_table = PageTable::from_token(token);
    let mut cur = addr;
    while cur < end {
        let vpn = VirtAddr::from(cur).floor();
        match page_table.translate(vpn) {
            Some(pte) => {
                let flags = pte.flags();
                if write && !flags.contains(PTEFlags::W) {
                    return false;
                }
                if !write && !flags.contains(PTEFlags::R) {
                    return false;
                }
            }
            None => return false,
        }
        cur = (cur & !0xfff) + 0x1000;
    }
    true
}

/// task exits and submit an exit code
pub fn sys_exit(_exit_code: i32) -> ! {
    trace!("kernel: sys_exit");
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// current task gives up resources for other tasks
pub fn sys_yield() -> isize {
    trace!("kernel: sys_yield");
    suspend_current_and_run_next();
    0
}

/// get time with second and microsecond (writes through the current task's
/// page table, so it works even if `TimeVal` spans two pages)
pub fn sys_get_time(ts: *mut TimeVal, _tz: usize) -> isize {
    trace!("kernel: sys_get_time");
    let token = current_user_token();
    let len = core::mem::size_of::<TimeVal>();
    if !user_range_ok(token, ts as usize, len, true) {
        return -1;
    }
    let us = get_time_us();
    let tv = TimeVal {
        sec: us / 1_000_000,
        usec: us % 1_000_000,
    };
    let src = unsafe { core::slice::from_raw_parts(&tv as *const TimeVal as *const u8, len) };
    let mut copied = 0usize;
    for chunk in translated_byte_buffer(token, ts as *const u8, len) {
        let n = chunk.len();
        chunk.copy_from_slice(&src[copied..copied + n]);
        copied += n;
    }
    0
}

/// trace syscall (lab1/lab2)
pub fn sys_trace(trace_request: usize, id: usize, data: usize) -> isize {
    trace!("kernel: sys_trace");
    let token = current_user_token();
    match trace_request {
        0 => {
            if !user_range_ok(token, id, 1, false) {
                return -1;
            }
            let buf = translated_byte_buffer(token, id as *const u8, 1);
            buf[0][0] as isize
        }
        1 => {
            if !user_range_ok(token, id, 1, true) {
                return -1;
            }
            let mut buf = translated_byte_buffer(token, id as *const u8, 1);
            buf[0][0] = data as u8;
            0
        }
        2 => current_task_syscall_count(id),
        _ => -1,
    }
}

/// mmap: `prot` bit0 = R, bit1 = W, bit2 = X.
pub fn sys_mmap(start: usize, len: usize, prot: usize) -> isize {
    trace!("kernel: sys_mmap");
    if len == 0 || start == 0 || start % 0x1000 != 0 {
        return -1;
    }
    if prot == 0 || prot & !0x7 != 0 {
        return -1;
    }
    if start.checked_add(len).is_none() {
        return -1;
    }
    if current_mmap(start, len, prot as u8) {
        0
    } else {
        -1
    }
}

/// munmap: start and len must be page aligned.
pub fn sys_munmap(start: usize, len: usize) -> isize {
    trace!("kernel: sys_munmap");
    if len == 0 || start % 0x1000 != 0 || len % 0x1000 != 0 {
        return -1;
    }
    if current_munmap(start, len) {
        0
    } else {
        -1
    }
}

/// change data segment size
pub fn sys_sbrk(size: i32) -> isize {
    trace!("kernel: sys_sbrk");
    if let Some(old_brk) = change_program_brk(size) {
        old_brk as isize
    } else {
        -1
    }
}

