# 实验四：文件系统与 I/O（ch6）

## 实验内容
在进程管理基础上引入 easy-fs 文件系统与块设备支持，需要实现：

- `sys_fstat`：获取已打开文件的状态；
- `sys_linkat`：为文件创建硬链接；
- `sys_unlinkat`：删除目录项并在无引用时回收文件。

## 实现要点

1. **磁盘 inode 的链接计数**：easy-fs 的 `DiskInode` 增加 `nlink` 字段，
   初始化时置 1；`Inode::link` 在目标目录中追加目录项并使 `nlink += 1`；
   `unlink` 删除目录项、`nlink -= 1`，减到 0 时释放该文件的数据块并回收 inode。
2. **stat**：`Inode::stat` 返回文件类型对应的 mode、`nlink` 与 inode 标识；
   `OSInode` 实现 `File::stat`，`sys_fstat` 先通过页表校验用户缓冲区再写入 `Stat`。
3. **硬链接**：`sys_linkat` 将用户路径翻译后由根目录创建目录项，新名字与原名字
   指向同一个 inode，fstat 中 dev/ino/nlink 保持一致。
4. **删除**：`sys_unlinkat` 在目录中移除对应目录项，最后一个链接删除后
   open 将返回 -1（ch6_file3 做大量 open/写/close/unlink 循环验证空间可回收）。
5. **前序功能迁移**：mmap/munmap、get_time、spawn、set_priority 从第五章移植，
   spawn/exec 改为从文件系统读取 ELF。

## 验证
本地使用 QEMU 8.2.2 运行官方检查器 `make -C ci-user test CHAPTER=6`，
文件读写、fstat、link、大量 open/unlink、fork/spawn、mmap、报告检查全部通过。
