# 实验三：进程管理（ch5）

## 实验内容
在地址空间的基础上实现进程管理与调度：

- `sys_get_time`、`sys_mmap`、`sys_munmap`（同上一章，适配进程页表）；
- `sys_spawn`：按 ELF 名称创建新进程；
- `sys_set_priority`：设置当前进程的调度优先级。

## 实现要点

1. **spawn**：根据用户传入的路径字符串查找 ELF，创建新的 `TaskControlBlock`
   （分配 PID、内核栈、独立地址空间），加入当前进程的 `children` 并写入父进程弱引用，
   最后放入就绪队列；返回新进程 PID，失败返回 -1。
2. **set_priority**：优先级必须 ≥ 2，否则返回 -1；成功时记录新的优先级并按
   `stride = BIG_STRIDE / priority` 更新步长，返回设置的优先级。
   `set_priority(10)` 返回 10，非法值（0、1、负数）返回 -1。
3. **stride 调度**：就绪队列中每次选择 `pass` 最小的进程运行，并在运行时
   将 `pass += stride`，从而让不同优先级的进程获得大致成比例的时间片。
4. **继承**：`fork` 出的子进程继承父进程的优先级与调度状态。
5. **mmap/mmap**：沿用上一章实现，检查页对齐、权限位与区域重叠。

## 验证
本地使用 QEMU 8.2.2 运行官方检查器 `make -C ci-user test CHAPTER=5`：
fork/exec/waitpid、spawn、set_priority、stride、mmap/unmap、报告检查均通过。
