# 内核架构与团队改动

[设计报告](../design.md) · [源码基线对照](https://github.com/laipuran/StarryOS/compare/2e075acc...ce74ce74) · [验证流程](../development/verification.md)

StarryOS 在 ArceOS 组件之上提供进程、虚拟内存和 Linux 系统调用兼容层。这些组件与系统调用实现一起链接进内核。竞赛版保留这一结构。团队的改动既有 `kernel/src` 中的内核逻辑，也有 `vendor` 中的底层组件补丁。以下按 `ce74ce74` 的调用路径说明两者如何配合。

```mermaid
flowchart TD
    A["用户空间：BusyBox、musl / glibc 程序"] --> B["Linux 系统调用入口"]
    B --> C["任务、信号与 IPC"]
    B --> D["文件描述符与 I/O"]
    B --> E["虚拟地址空间"]
    D --> F["管道、VFS、套接字"]
    F --> G["axfs-ng / axnet-ng"]
    F -->|阻塞与唤醒| H["axtask / axsync"]
    C --> H
    E --> I["页表与 axcpu"]
    G --> J["QEMU virt：RISC-V / LoongArch"]
    H --> J
    I --> J
```

## 沿着一次系统调用读源码

从[系统调用分派](../../kernel/src/syscall/mod.rs)进入[文件读写](../../kernel/src/syscall/fs/io.rs)。同一次 `write`，文件描述符可以指向管道、磁盘文件或套接字。调用者看到的返回值是字节数或错误码；要判断实现是否正确，还要检查其他进程此时能读到什么。

### 管道和进程间通信

[管道](../../kernel/src/file/pipe.rs)允许大请求分段写入，但小于等于 `PIPE_BUF` 的记录需要整体交付。空间不足时，阻塞写等待空间，非阻塞写保留原队列。读者腾出空间和其他线程扩容都可能使写者重新具备运行条件。详见[问题与验证](../development/verification.md#复核管道短写)。

其他 IPC 对象的等待条件不同。例如 [System V 信号量](../../kernel/src/syscall/ipc/sem.rs)分别跟踪等待值归零和等待资源增加的任务。核查这条路径时要区分权限检查、等待登记和退出清理；管道探针无法覆盖这些语义。

### 文件系统：最后一个引用消失时

进程读完文件立即关闭，随后又打开同一文件。若每次都逐页丢弃缓存，第二次读取可能再次访问磁盘。竞赛版在 [axfs-ng 文件缓存](../../vendor/axfs-ng-0.3.0-preview.2/src/highlevel/file.rs)的释放路径中检查以下条件：

1. 其他句柄或映射仍持有缓存时，由现有持有者继续使用。
2. 对象已失效时，丢弃对应页。对仍有效且没有驱逐监听器的 ext4 普通文件，尝试原地写回。
3. 成功后把共享缓存交给有界的 `reopen_cache`，重开时按文件身份尝试取回。失败时保留缓存状态并报告错误，避免把未写回的页当成干净页。

验证时应分别检查同文件重开、截断、删除重建和共享映射。删除后若新文件获得不同 inode，只能证明不同对象的隔离；复用同一 inode 编号需要另有证据。相关改动见[关闭与重开时复用页缓存](https://github.com/laipuran/StarryOS/commit/83079d8cf977b6328318caa67c596463cd375637)。

### 网络：发送返回后由谁持有数据

`ce74ce74` 合入的[回环优化](https://github.com/laipuran/StarryOS/pull/314)涉及 [Socket](../../kernel/src/file/net.rs) 和[页帧管理](../../kernel/src/mm/zc.rs)。TCP 或 UDP 回环套接字支持该路径时，内核检查缓冲区地址和长度是否按 4 KiB 对齐，单次最多处理 64 页。未对齐、长度不合适或套接字不支持时走普通复制路径。

发送端只固定已驻留、可写的私有 COW 页。队列持有帧引用，发送方页表项降为只读。于是发送方再次写入时会触发写时复制，接收方仍能读到发送时的内容。若队列没有接收这些页，发送路径释放额外引用。接收端也要验证目标映射，满足条件才安装页帧。这个设计用页表操作和引用管理换取减少数据复制的机会。

复核时可让发送方在接收前立刻改写原缓冲区，并比较对齐、偏移一个字节和超过上限的请求。先核对收到的内容和返回长度，再比较吞吐量。[报告中的历史回分](../design.md#如何解读评测结果)早于该优化。

## 从就绪检查到任务调度

| 路径 | 竞赛版的选择 | 需要保持的行为 |
| --- | --- | --- |
| [文件描述符表](../../kernel/src/file/mod.rs)与 [select](../../kernel/src/syscall/io_mpx/select.rs) | 按位图扫描感兴趣的描述符。`scan_same_file` 确认它们引用同一文件后，可以查询一次就绪状态，再应用各组掩码。 | 多个描述符可引用同一对象，返回集合仍要区分读、写和异常；无效描述符要报告错误。 |
| [信号处理动作](../../kernel/src/syscall/signal.rs) | `rt_sigaction` 路径优先取得已有动作指针，无法直接读取时使用回退值。 | 先检查信号编号和集合大小；新旧动作地址相同时保留原有的先写旧值、再读新值顺序。 |
| [空闲任务](../../vendor/axtask-0.3.0-preview.2/src/api.rs) | 进入等待中断指令前检查唤醒标记。 | 回收期间保留抢占保护；就绪检查后到达的唤醒不能丢失。 |

## 双架构与内存管理

两个架构共用[地址空间克隆](../../kernel/src/mm/aspace/mod.rs)和 [COW 后端](../../kernel/src/mm/aspace/backend/cow.rs)。`fork` 可以在每次克隆的预算内提前复制部分私有页；回环传输则借用同一套帧引用和写保护机制来保持发送快照。两者都要维护页表权限和物理帧生命周期。

平台差异集中在启动参数、设备发现、异常处理和地址翻译等位置。核对用户内存访问时，可并排阅读 [RISC-V](../../vendor/axcpu-0.3.0-preview.8/src/riscv/user_copy.S) 和 [LoongArch](../../vendor/axcpu-0.3.0-preview.8/src/loongarch64/user_copy.S) 的复制例程。架构优化还要经受压力负载检验，参见[撤回 LoongArch ASID 优化的案例](../design.md#如何解读评测结果)。
