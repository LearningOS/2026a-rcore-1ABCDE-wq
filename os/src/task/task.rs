//! Types related to task management

use super::TaskContext;
use crate::config::MAX_SYSCALL_NUM;

/// The task control block (TCB) of a task.
#[derive(Copy, Clone)]
pub struct TaskControlBlock {
    /// The task status in it's lifecycle
    pub task_status: TaskStatus,
    /// The task context
    pub task_cx: TaskContext,
    /// Number of syscalls this task has issued so far
    pub syscall_count: usize,
    /// Syscall ids, in issue order
    pub syscall_ids: [usize; MAX_SYSCALL_NUM],
    /// Syscall return values, in issue order
    pub syscall_ret: [isize; MAX_SYSCALL_NUM],
    /// Whether tracing is enabled for this task
    pub tracing: bool,
}

/// The status of a task
#[derive(Copy, Clone, PartialEq)]
pub enum TaskStatus {
    /// uninitialized
    UnInit,
    /// ready to run
    Ready,
    /// running
    Running,
    /// exited
    Exited,
}
