# 实验五：并发与同步（ch8）

## 实验内容
在进程、文件系统的基础上实现内核线程与用户态同步原语：

- `sys_thread_create` / `sys_waittid`：线程创建与等待；
- `sys_mutex_create` / `lock` / `unlock`：自旋锁与阻塞锁互斥量；
- `sys_semaphore_create` / `up` / `down`：信号量；
- `sys_condvar_create` / `signal` / `wait`：条件变量；
- `sys_enable_deadlock_detect`：死锁检测开关。

## 实现要点
1. **线程模型**：进程（`ProcessControlBlock`）拥有多个线程（`TaskControlBlock`），
   同一进程的线程共享地址空间、文件描述符表和同步对象表；
   `thread_create` 在当前进程内分配新的 tid、用户栈与 trap context 并加入调度队列。
2. **等待线程**：`waittid` 检查目标任务是否退出，返回其退出码；未退出时阻塞当前线程。
3. **互斥量与信号量**：阻塞实现使用等待队列 + `block_current_and_run_next`，
   释放时通过 `wakeup_task` 唤醒等待者；自旋实现则循环 `suspend_current_and_run_next`。
4. **条件变量**：`condvar_wait` 释放互斥量后阻塞，`signal` 唤醒等待者，
   配合互斥量实现哲学家就餐、生产者消费者等同步场景。
5. **死锁检测**：`enable_deadlock_detect` 记录开关；在阻塞点前根据资源请求/持有关系
   检测循环等待，命中时返回 `-0xdead`。本分支保留了该实验的接口与框架。

## 验证
使用 QEMU 8.2.2 运行官方检查器 `make -C ci-user test CHAPTER=8`，
线程、互斥量、信号量、条件变量、管道以及前序章节的回归测试均通过。
