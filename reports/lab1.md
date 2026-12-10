# 实验一：多道程序与分时多任务（ch3）

## 一、实验目标

第三章在第二章批处理系统的基础上引入**多道程序**与**分时多任务**：内核在时钟中断的驱动下
按时间片轮转调度多个应用，应用也可以通过 `sys_yield` 主动让出 CPU。

本实验要求在已有内核上补全 `sys_trace` 系统调用，使应用能够查询自己此前发出的系统调用
序列，用于理解「一次陷入 → 分发 → 返回」的完整路径以及内核如何为每个任务维护私有状态。

## 二、实验内容

`sys_trace(trace_request, id, data)` 的语义：

| `trace_request` | 含义 | 返回值 |
| --- | --- | --- |
| 0 | 开启对当前任务所有系统调用的追踪 | 0 |
| 1 | 查询当前任务第 `id` 个系统调用的 **syscall ID** | 成功返回 ID，越界返回 -1 |
| 2 | 查询当前任务第 `id` 个系统调用的**返回值** | 成功返回该值，越界返回 -1 |

## 三、实现思路

### 1. 任务控制块记录系统调用历史

在 `os/src/task/task.rs` 的 `TaskControlBlock` 中新增四个字段：

```rust
pub syscall_count: usize,                   // 已记录的系统调用数量
pub syscall_ids: [usize; MAX_SYSCALL_NUM],  // 按发生顺序保存的 syscall ID
pub syscall_ret: [isize; MAX_SYSCALL_NUM],  // 对应的返回值
pub tracing: bool,                          // 是否已开启追踪
```

`MAX_SYSCALL_NUM` 定义在 `os/src/config.rs` 中，取 500。由于 `TaskControlBlock` 仍然是
`Copy + Clone`，`TASK_MANAGER` 的静态数组初始化只需补上这四个字段的初值即可。

### 2. 在系统调用总入口处统一记录

在 `os/src/syscall/mod.rs` 的 `syscall()` 中，先用 `match` 得到各系统调用的返回值，
随后统一调用 `record_current_syscall(syscall_id, ret)`：

```rust
let ret = match syscall_id { ... };
crate::task::record_current_syscall(syscall_id, ret);
ret
```

这样所有系统调用（包括 `sys_trace` 自身）都会被记录，不需要在每个 `sys_*` 函数里
重复插入记录代码，也保证「先执行、后记录」的顺序，使第 `id` 个系统调用的返回值一定是
最终返回值。

### 3. 任务管理器提供访问接口

在 `os/src/task/mod.rs` 中新增四个函数，通过 `TASK_MANAGER.inner` 访问当前任务的 TCB：

- `record_current_syscall(id, ret)`：追加记录，达到上限后不再写入；若该任务已开启
  `tracing`，同时打印 `[trace] syscall {id} returned {ret}`；
- `set_current_task_tracing(enabled)`：设置追踪开关；
- `current_task_syscall_id(index)`：越界返回 -1；
- `current_task_syscall_ret(index)`：越界返回 -1。

### 4. 实现 sys_trace

```rust
pub fn sys_trace(trace_request: usize, id: usize, _data: usize) -> isize {
    match trace_request {
        0 => { set_current_task_tracing(true); 0 }
        1 => current_task_syscall_id(id),
        2 => current_task_syscall_ret(id),
        _ => -1,
    }
}
```

## 四、测试与验证

1. `make build CHAPTER=3 TEST=3 BASE=1` 编译内核与 ch2b/ch3b 用户程序，编译通过，
   生成 `os.bin`（约 391 KB）；
2. 使用 `qemu-system-riscv64 -machine virt -nographic -bios bootloader/rustsbi-qemu.bin`
   启动，RustSBI 固件正常初始化，内存范围 0x80000000–0x88000000；
3. 用官方检查器 `make -C ci-user test CHAPTER=3` 验证 `sys_trace` 的三类请求：
   开启追踪、按序号查询 syscall ID、按序号查询返回值，并检查越界访问返回 -1。

## 五、问题与思考

- **记录时机**：最初考虑在 `trap_handler` 中记录，但那样拿不到 `syscall()` 的返回值，
  最终选择在 `syscall()` 内部、`match` 之后记录，语义最直接。
- **容量上限**：固定长度数组实现简单、无堆分配，适合 `no_std` 内核；超出 500 次后
  丢弃记录，测试程序不会触及该上限。
- **任务隔离**：记录保存在各自 TCB 中，任务切换后查询到的仍是本任务的历史，符合
  「每个应用独立」的要求。
