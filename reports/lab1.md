# 实验一：多道程序与分时多任务（ch3）

## 实验目标
在第三章多道程序/分时多任务内核上实现 `sys_trace` 系统调用，
并保持系统既能运行批处理/分时应用，又能向应用提供内核态诊断能力。

## 实现内容

`sys_trace(trace_request, id, data)` 的三种请求：

| trace_request | 含义 |
| --- | --- |
| 0 (`Read`) | 读取用户地址 `id` 处的一个字节并返回 |
| 1 (`Write`) | 向用户地址 `id` 写入 `data` 的低 8 位 |
| 2 (`Syscall`) | 返回当前任务调用系统调用 `id` 的累计次数 |

## 关键设计

1. **按 syscall ID 计数**：在 `os/src/task/mod.rs` 中为每个任务维护
   `SYSCALL_KINDS` / `SYSCALL_COUNTS` 两个小数组（每任务 64 类），
   记录每种 syscall 被调用的次数，而不是保存完整调用序列。
   这样不会因为 `sleep` 产生的大量 `sys_yield` 而溢出，也不会占用过多内存。
2. **先记录后分发**：在 `os/src/syscall/mod.rs` 的 `syscall()` 入口处、
   `match` 分发之前调用 `record_current_syscall(id)`。
   因此 `sys_trace` 自身也会被计入，与测试程序
   `assert_eq!(2, count_syscall(SYSCALL_TRACE))` 的预期一致。
3. **用户地址读写**：第三章采用恒等映射，`sys_trace` 中的 Read/Write
   请求直接读写用户传入的地址，并按用户库约定在空地址时返回 -1。

## 测试验证

本地使用 QEMU 8.2.2 和官方检查器
`make -C ci-user test CHAPTER=3` 运行，结果：

```
[PASS] get_time OK! (7/7)
[PASS] Test sleep OK!
[PASS] current time_msec = ...
[PASS] time_msec = ... after sleeping ... ticks, delta = ...ms!
[PASS] Test sleep1 passed!
[PASS] string from task trace test
[PASS] Test trace OK!
Report for lab1 found.
```

7/7 全部通过，说明 `get_time`、`sleep`、task trace 计数等功能均正确。
