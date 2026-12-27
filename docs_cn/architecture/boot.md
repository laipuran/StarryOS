# 启动与系统调用

[内核架构](README.md) · [设计报告](../design.md)

## 内核与设备

[Makefile](../../Makefile) 为两个目标生成 `kernel-rv` 和 `kernel-la`。QEMU 直接加载 ELF。RISC-V 通过 VirtIO MMIO 访问测试盘，LoongArch 通过 VirtIO PCI 访问。两者都从测试盘读取用户程序，另挂载含执行器的辅助盘。

## 初始用户进程

[内核入口](../../src/main.rs) 把启动脚本作为参数交给 `/musl/busybox sh -c`。[进程初始化](../../kernel/src/entry.rs) 挂载伪文件系统、建立用户地址空间并装载 BusyBox。首个 shell 来自 musl 目录；[启动脚本](../../src/init.sh) 随后按目标 libc 切换工作目录和环境，分别启动两套程序。

## LoongArch 动态解释器

[内核构建脚本](../../kernel/build.rs)只在 LoongArch 目标上从源码编译带调度补丁的 musl 解释器。[初始化文件系统](../../kernel/src/pseudofs/mod.rs)时，内核将其写入 `/lib64/ld-musl-loongarch-lp64d.so.1`，并为 `ld-musl-loongarch64.so.1` 建立符号链接。这样，启动脚本在两套 libc 之间切换 `/lib` 时，两个解释器入口都不变。

[ELF 装载器](../../kernel/src/mm/loader.rs)读取 `PT_INTERP` 指定的路径，找到解释器后才清除进程的旧地址空间。解释器不存在或不可读时，原程序仍可处理 `exec` 失败。没有 `PT_INTERP` 的程序直接从自身入口执行。调度接口的兼容范围见[设计报告](../design.md#loongarch-的-musl-调度接口)。

## 系统调用分派

从[系统调用分派](../../kernel/src/syscall/mod.rs)进入[文件读写](../../kernel/src/syscall/fs/io.rs)。同一次 `write`，文件描述符可以指向管道、磁盘文件或套接字。文件描述符表负责解析用户传入的编号，具体对象决定数据的存放位置、阻塞条件和返回值。参见[文件系统](filesystems.md)、[管道](ipc.md)和[套接字](network.md)。

LTP Runner 与测试程序均在用户态运行。Runner 监督进程并记录退出状态，测试程序输出断言。
