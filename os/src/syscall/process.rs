//! Process management syscalls
use crate::{
    task::{
        current_task_syscall_id, current_task_syscall_ret, exit_current_and_run_next,
        set_current_task_tracing, suspend_current_and_run_next,
    },
    timer::get_time_us,
};

#[repr(C)]
#[derive(Debug)]
pub struct TimeVal {
    pub sec: usize,
    pub usec: usize,
}

/// task exits and submit an exit code
pub fn sys_exit(exit_code: i32) -> ! {
    trace!("[kernel] Application exited with code {}", exit_code);
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// current task gives up resources for other tasks
pub fn sys_yield() -> isize {
    trace!("kernel: sys_yield");
    suspend_current_and_run_next();
    0
}

/// get time with second and microsecond
pub fn sys_get_time(ts: *mut TimeVal, _tz: usize) -> isize {
    trace!("kernel: sys_get_time");
    let us = get_time_us();
    unsafe {
        *ts = TimeVal {
            sec: us / 1_000_000,
            usec: us % 1_000_000,
        };
    }
    0
}

/// trace syscall
///
/// - `trace_request == 0`: start tracing every syscall of the current task (returns 0)
/// - `trace_request == 1`: return the syscall id of the task's `id`-th syscall
/// - `trace_request == 2`: return the return value of the task's `id`-th syscall
pub fn sys_trace(trace_request: usize, id: usize, _data: usize) -> isize {
    trace!("kernel: sys_trace");
    match trace_request {
        0 => {
            set_current_task_tracing(true);
            0
        }
        1 => current_task_syscall_id(id),
        2 => current_task_syscall_ret(id),
        _ => -1,
    }
}
