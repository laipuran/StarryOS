# StarryOS 竞赛版：操作系统设计与分析

武汉大学 · 又是内核队 · 2026 年操作系统设计赛中西部与华南区域赛 · OS 内核实现赛道

这份报告以 `5cf6a37e` 为源码基线。我们要让同一套内核实现服务于 RISC-V 64 和 LoongArch64 上的 musl、glibc 程序。两套 libc 调用同一个内核接口，但系统调用的组合、阻塞时机和内存访问模式可能不同。因而检查一个改动时，既要看应用能否跑完，也要看内核是否仍满足应用依赖的语义。下面用三个例子说明如何判断。

[内核架构与团队改动](architecture/README.md)补充了截至 `ce74ce74` 的文件缓存、描述符、信号和网络路径。[验证流程](development/verification.md)说明队员如何与 AI 编程助手复现和核查改动。评测数据单独标明对应的提测版本。

## 从内核启动到用户程序

竞赛版基于 [StarryOS `2e075acc`](https://github.com/Starry-OS/StarryOS/tree/2e075accf4fb0aefdd1d252ebd9ccf29727d9923)，沿用其基于 ArceOS 的宏内核架构、进程模型和 Linux 系统调用兼容层。[相对上游的差异](https://github.com/laipuran/StarryOS/compare/2e075acc...5cf6a37e)包括双架构构建、内核与底层组件修改，以及用户态测试执行器。下文区分已有机制与竞赛分支上的改动。

1. [Makefile](../Makefile) 为两个目标生成 `kernel-rv` 和 `kernel-la`。QEMU 直接加载 ELF。RISC-V 通过 VirtIO MMIO 访问测试盘，LoongArch 通过 VirtIO PCI 访问。两者都从测试盘读取用户程序，另挂载含执行器的辅助盘。
2. [内核入口](../src/main.rs) 把启动脚本作为参数交给 `/musl/busybox sh -c`。[进程初始化](../kernel/src/entry.rs) 挂载伪文件系统、建立用户地址空间并装载 BusyBox。首个 shell 来自 musl 目录；[启动脚本](../src/init.sh) 随后按目标 libc 切换工作目录和环境，分别启动两套程序。
3. 测试进程通过系统调用访问内核。以管道为例，内核文件对象持有缓冲区，任务调度器负责阻塞和唤醒。用户态执行器只负责启动、监督与回收进程，断言来自测试程序自身。

## 管道：缓冲区能写入一部分时怎么办

设两个写者各写入一条 128 字节的记录，管道只剩 64 字节。若第一个写者先交付 64 字节再睡眠，第二个写者可能在它恢复前插入自己的记录。最后读到的字节总数仍然正确，但记录边界已经损坏。

竞赛版的[管道实现](../kernel/src/file/pipe.rs)把 `size <= PIPE_BUF` 的请求标为原子写。`try_write` 在持有缓冲区锁时检查剩余容量。空间不足时保留原有队列，阻塞写进入等待路径，非阻塞写返回 `EAGAIN`。空间足够时，即使记录跨过环形缓冲区末尾，也在同一临界区内填充两段空间并推进写指针。释放锁后再通知读者。较大的写请求允许分段推进，避免等待超过缓冲区容量的连续空间。

[并发探针](../tests/probes/pipe-atomicity.c)分别检查两类错误：并发写入的短记录有没有交错；非阻塞写失败后，原有字节数和内容有没有变化。只检查返回值会漏掉后者。复测入口见 [xtest 的 `probe` 示例](testing/README.md#宿主机-xtest)。

## fork：为减少写时复制缺页，最多提前复制多少

写时复制（COW）让父子进程先共享物理页，等某一方写入时再拆分。子进程很快执行 `exec` 时，这能省掉大量复制。若父子进程马上都修改栈等私有页，则可能先为共享页收紧写权限，随后又因写缺页重新映射，增加异常处理和 TLB 失效的开销。

竞赛版在[克隆地址空间](../kernel/src/mm/aspace/mod.rs)时设置 **每次 fork 共用的 64 KiB 预算**，遍历映射时把剩余额度传给各后端。[COW 后端](../kernel/src/mm/aspace/backend/cow.rs)遇到已映射、具有写权限的私有页，且余额能覆盖整页时，为子进程分配新帧并复制内容，映射成功后扣减预算。映射失败时释放尚未使用的新帧。其余页继续走原有共享和写保护路径，共享内存由独立后端处理。

以 4 KiB 页为例，一次最多预拷贝 16 页，即使进程有数百个映射也共用这 16 页的额度。这个上限约束的是提前复制的数据量。它无法预知哪些页将被修改，子进程立即 `exec` 时仍可能浪费这部分工作。要判断收益，需要分别测量立即 `exec` 和父子进程反复写私有页的负载，并核对父子写入是否相互隔离。

## 调度：检查完就绪队列之后发生唤醒

空闲任务回收退出任务并让出 CPU。若没有其他任务可运行，它准备执行等待中断指令。此时若中断先到达、唤醒了任务并返回，CPU 随后才进入等待，刚就绪的任务可能要等下一次中断才运行。单看队列中的任务数，很难发现这段额外延迟。

竞赛版在 [axtask 的 `run_idle`](../vendor/axtask-0.3.0-preview.2/src/api.rs) 中把最后一次检查与等待放到同一段关中断、禁止抢占的区域。若已有待抢占标记，就消费标记并返回循环；否则执行 `wait_for_irqs_masked`，恢复中断后处理挂起的中断。这样既保留回收期间的抢占保护，又能处理检查之后到达的唤醒。

这条路径依赖两个 QEMU 目标在屏蔽中断期间仍能被待处理中断唤醒的行为，只在相应平台且启用 `irq` 和 `preempt` 时使用。下文引用的评测早于该改动，不能据此判断它改善了多少延迟。

## 如何在四种组合上验证改动

本地开发时，我们把“快速找到失败”和“按竞赛顺序复现”分成两次实验。[分片扫描](testing/parallel-testing.md)让同架构的多个快照实例复用一次构建，缩小可疑用例范围。若故障依赖于前序程序留下的资源状态，新虚拟机可能掩盖问题。此时按[竞赛前序](testing/README.md#ltp-验证入口)运行到目标用例，并核对它之前的输出。

在客体内，独立的 [LTP Runner](testing/ltp-runner-design.md) 给每个程序设置时限，记录真实退出状态和进程清理结果；在宿主机上，[xtest](testing/xtest-guide.md) 把断言、覆盖缺口和原始日志位置关联到具体源码与环境。开发者可以读中文摘要，AI 助手按同一轮的 JSON 定位日志，审阅者再从原文核查结论。比赛构建与运行均可独立于宿主工具完成。

## 如何解读评测结果

一次优化曾尝试在 LoongArch 上用地址空间标识符（ASID）减少整次 TLB 刷新。`hackbench` 压力测试出现回归后，[`d969bac7`](https://github.com/laipuran/StarryOS/commit/d969bac76cb653a78839d30b832265eb46360c91) 撤回该改动，恢复切换地址空间时刷新用户 TLB。撤回后本地 LA glibc 的四项 `cyclictest` 通过，竞赛流程继续运行到后续组结束。这支持撤回决定，尚不足以定位造成回归的具体翻译条目。

[12 月 25 日 22:19 提交的官方评测快照](https://github.com/laipuran/StarryOS/blob/7c1d323111b041759d0abfa23ec7b7cf0fd1883e/docs_cn/testing/contest-results.md)以 `d969bac7` 为提测基线。平台总分为 2722.332218866067，四组 `basic` 各 102 分、`busybox` 各 54 分，LA musl 的 `cyclictest` 为 0 分。后者与本地 LA **glibc** 的记录属于不同组合。平台未显示提交哈希，实际加载的 ELF 也未核实。

覆盖范围还有两项限制：

- 测试盘里有会长时间阻塞的程序。为给两个 libc 都留出执行时间，[LTP 执行器](testing/ltp-runner-design.md)按盘上顺序串行执行共同清单，超时后清理进程组和同会话后代，无法确认清理完成时停止。自行执行、单项超时与组内筛选的合规性仍待赛事方确认。全量路径和竞赛路径的复现方式见执行器设计。
- 该轮清单请求 792 项，每组有 788 项评分。两架构的串口日志都在 musl 第 520 项达到 1 MB 上限。日志截断只说明后续输出不可见；平台缺少的四项也无法据此判定通过或失败。最新一轮见[官方评测记录](testing/contest-results.md)，本地结果另见[集成评测](testing/local-test-results.md)。

## 第三方来源与许可

StarryOS 自身源码沿用 [Apache-2.0](../LICENSE)，原始贡献者及版权声明见 [NOTICE](../NOTICE)。竞赛分支沿用并修改了上游内核、启动脚本和构建流程。第三方组件分别适用其包清单、许可文件和文件头中的条款。内核、用户态执行器和宿主机验证工具分别由 [Cargo.lock](../Cargo.lock)、[runner/Cargo.lock](../runner/Cargo.lock) 和 [tools/xtest/Cargo.lock](../tools/xtest/Cargo.lock) 记录依赖。

下表按用途列出截至 `ce74ce74` 相对[首次离线导入 `00b008ab`](https://github.com/laipuran/StarryOS/tree/00b008abbc0c98a8f96f672664d4b66e3c58a9a9/vendor)修改了源码的 21 个包。链接指向仓库内对应版本的包清单，便于核对作者、来源和许可。其余离线包可在 [vendor](../vendor/) 按包名和版本查找，其中也包含构建工具、标准库和其他目标平台的依赖。

| 使用位置 | 涉及的上游组件 |
| --- | --- |
| 内存分配和对象槽位 | [axalloc](../vendor/axalloc-0.3.0-preview.2/Cargo.toml)、[axallocator](../vendor/axallocator-0.2.0/Cargo.toml)、[bitmap-allocator](../vendor/bitmap-allocator-0.2.1/Cargo.toml)、[flatten_objects](../vendor/flatten_objects-0.2.4/Cargo.toml) |
| 启动、架构和页表 | [axruntime](../vendor/axruntime-0.3.0-preview.2/Cargo.toml)、[axcpu](../vendor/axcpu-0.3.0-preview.8/Cargo.toml)、[axplat-loongarch64-qemu-virt](../vendor/axplat-loongarch64-qemu-virt-0.3.1-pre.6/Cargo.toml)、[page_table_entry](../vendor/page_table_entry-0.6.1/Cargo.toml)、[page_table_multiarch](../vendor/page_table_multiarch-0.6.1/Cargo.toml) |
| 文件系统和挂载 | [axfs-ng](../vendor/axfs-ng-0.3.0-preview.2/Cargo.toml)、[axfs-ng-vfs](../vendor/axfs-ng-vfs-0.1.1/Cargo.toml)、[axfatfs](../vendor/axfatfs-0.1.0-pre.0/Cargo.toml)、[lwext4_rust](../vendor/lwext4_rust-0.2.0/Cargo.toml) |
| 任务、同步和事件通知 | [axtask](../vendor/axtask-0.3.0-preview.2/Cargo.toml)、[axsync](../vendor/axsync-0.3.0-preview.2/Cargo.toml)、[axpoll](../vendor/axpoll-0.1.2/Cargo.toml) |
| ELF 装载、进程和信号 | [kernel-elf-parser](../vendor/kernel-elf-parser-0.3.4/Cargo.toml)、[starry-process](../vendor/starry-process-0.2.0/Cargo.toml)、[starry-signal](../vendor/starry-signal-0.3.0/Cargo.toml) |
| 套接字和协议栈 | [axnet-ng](../vendor/axnet-ng-0.3.0-preview.2/Cargo.toml)、[starry-smoltcp](../vendor/starry-smoltcp-0.12.1-preview.1/Cargo.toml) |

`lwext4_rust` 的包清单声明 GPL-2.0，附有 [GPLv2 文本](../vendor/lwext4_rust-0.2.0/LICENSE.GPLv2)。其封装的 [lwext4](https://github.com/gkostka/lwext4) C 源码另有[许可说明](../vendor/lwext4_rust-0.2.0/c/lwext4/LICENSE)及逐文件版权声明。`axcpu` 的 [RISC-V 用户内存复制例程](../vendor/axcpu-0.3.0-preview.8/src/riscv/user_copy.S)沿用上游对 Linux v6.16 `arch/riscv/lib/uaccess.S` 的参考说明。

上游沿用的[帧缓冲设备类型定义](../kernel/src/pseudofs/dev/fb.rs)在源码中注明来源为 [Tangzh33/asterinas](https://github.com/Tangzh33/asterinas)。该引用的范围是设备类型定义。本文原创内容采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.zh-hans)，署名为武汉大学又是内核队。

## AI 工具使用说明

以下根据队员说明和可核实的开发记录列举交互方式。OpenCode 是任务执行工具，本报告整理时使用的客户端版本为 v2.6.7。前期工具版本未单独记录。以下为任务摘要，未统计全项目的代码生成和人工修改比例。

| 环节 | 工具与模型 | 交互方式和判断依据 |
| --- | --- | --- |
| 前期验证工具与内核修复 | OpenCode / `gpt-6.3-astra`、`gpt-6-luna` | 队员在 [xtest](testing/xtest.md) 的设计和实现中使用两个模型讨论测试流程、辅助编写工具代码，也使用它们分析 LTP 用例失败并辅助修改内核。 |
| 代码实现与修订 | OpenCode / `deepseek-v4.1-flash` | 要求实现 ext4 普通文件同步后跨关闭、重开复用干净页，保留实际写回和下层同步。复核时指出共享可写映射在写盘期间可能继续修改页面，要求调整回调顺序，并保留写回失败时的缓存页。 |
| 性能实验 | OpenCode / `deepseek-v4.1-flash` | 指定轮转调度时间片作为变量，要求比较 `iozone` 表现和阻塞唤醒延迟；收益相近时优先考虑较短时间片，检查公平性风险。 |
| 回归定位 | OpenCode / `deepseek-v4.1-flash` | 从 LA glibc 的 `shmat03` 超时出发，要求固定容器和测试盘快照，先单项复现，再检查同族共享内存用例，分别报告复现频率、证据和仍未验证的组合。 |
| 集成验证 | OpenCode / `deepseek-v4.1-flash` | 指定候选补丁和测试条件，要求核对 ELF、运行网络测试和回归探针。评审发现风险时暂停验收，保留已有结果，修订候选后重新验证。 |
| 参赛材料 | OpenCode / `gpt-6.3-astra` | 根据赛事章程和技术方案检查材料，阅读源码、提交历史和已有评测记录，生成本报告初稿并整理文档入口及许可说明。 |
