# 内核架构

[设计报告](../design.md) · [源码基线对照](https://github.com/laipuran/StarryOS/compare/2e075acc...169c770c) · [验证流程](../development/verification.md)

StarryOS 在 ArceOS 组件之上提供进程、虚拟内存和 Linux 系统调用兼容层。这些组件与系统调用实现一起链接进内核。竞赛版保留这一结构。团队的改动既有 `kernel/src` 中的内核逻辑，也有 `vendor` 中的底层组件补丁。以下按 `169c770c` 的调用路径说明两者如何配合。

```mermaid
flowchart TD
    A["用户空间：BusyBox、musl / glibc 程序"] --> B["Linux 系统调用入口"]
    B --> C["任务、信号与 IPC"]
    B --> D["文件描述符与 I/O"]
    B --> E["虚拟地址空间"]
    D --> F["VFS、套接字"]
    D -->|管道读写| H
    F --> G["axfs-ng / axnet-ng"]
    F -->|阻塞与唤醒| H["axtask / axsync"]
    C --> H
    E --> I["页表与 axcpu"]
    G --> J["QEMU virt：RISC-V / LoongArch"]
    H --> J
    I --> J
```

## 子系统

| 文档 | 主要接口与机制 |
| --- | --- |
| [启动与系统调用](boot.md) | QEMU 加载、设备总线、初始进程、动态解释器和系统调用分派 |
| [进程与调度](process.md) | 进程创建与退出、空闲任务、信号处理 |
| [虚拟内存](memory.md) | 地址空间克隆、写时复制、扩堆、缺页和映射权限 |
| [文件系统与描述符](filesystems.md) | `select` 就绪检查、ext4 写回、临时文件与共享映射 |
| [进程间通信](ipc.md) | 管道原子写、阻塞和唤醒、System V 信号量 |
| [网络](network.md) | 回环套接字、页帧传递与缓冲区所有权 |

平台启动与内核实现的版本范围见[设计报告](../design.md)。评测记录有独立的提测基线，不能据此推断后续优化的收益。
