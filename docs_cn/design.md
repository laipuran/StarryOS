# StarryOS 竞赛版：操作系统设计与分析

武汉大学 · 又是内核队 · 2026 年操作系统设计赛中西部与华南区域赛 · OS 内核实现赛道

我们要让同一套内核实现服务于 RISC-V 64 和 LoongArch64 上的 musl、glibc 程序。两套 libc 调用同一个内核接口，但系统调用的组合、阻塞时机和内存访问模式可能不同。因而检查一个改动时，既要看应用能否跑完，也要看内核是否仍满足应用依赖的语义。

本报告和[内核架构](architecture/README.md)以[竞赛版 `169c770c`](https://gitlab.eduxiji.net/T2026104869912836/starryos/-/tree/169c770c717e90d03cd06744e6de53fc66a2d745)为源码基线。下文的官方评测早于这一版本，不能用来判断后续改动的性能收益。

## 系统架构

竞赛版基于 [StarryOS `2e075acc`](https://github.com/Starry-OS/StarryOS/tree/2e075accf4fb0aefdd1d252ebd9ccf29727d9923)，沿用其基于 ArceOS 的宏内核架构、进程模型和 Linux 系统调用兼容层。[相对上游的差异](https://github.com/laipuran/StarryOS/compare/2e075acc...169c770c)包括双架构构建、内核与底层组件修改，以及用户态测试执行器。下文区分已有机制与竞赛分支上的改动。

[双架构启动](architecture/boot.md)共用用户态初始化流程。平台差异主要体现在设备总线、地址翻译和用户内存访问。内核提供进程、地址空间及文件对象；客体执行器在用户态管理测试进程，宿主工具独立收集测试结果。

## 内核设计与取舍

### 并发写入

多个进程向同一条管道写入短记录时，分段写入会破坏记录的原子性。[管道实现](architecture/ipc.md)把容量判断和数据提交放在同一临界区。短记录需要足够的可用空间，大请求允许分段推进，以免等待超过管道容量的空间。

### 内存复制

`fork` 后共享私有页可以减少复制，但随后频繁写入会引入缺页和页表更新开销。[地址空间克隆](architecture/memory.md)在每次创建子地址空间时限制提前复制的总字节数，让多个映射共享预算，控制子进程立即执行 `exec` 时的额外开销。

### 堆增长与首次写入

程序反复用 `brk` 扩堆时，每次都新建映射会把连续的堆切成许多小段。我们只向前合并紧邻、权限和页大小都相同的私有匿名堆映射，保留独立的后继映射。合并的是虚拟地址区间，不必同时分配物理页。

物理页何时分配取决于写入模式。[匿名页缺页处理](architecture/memory.md#堆增长与首次写入)先按需分配单页，确认连续写入后才扩大分配窗口。这能减少顺序写入时的缺页次数，同时限制访问模式突然转为稀疏时多占的内存。

### 临时文件与共享映射

短命文件常在写入后立即删除。竞赛版将 `/var/tmp` 挂载为[有容量限制的内存文件系统](architecture/filesystems.md#临时文件与共享映射)，以重启后不保留文件为代价，避免把临时数据写入磁盘。普通读写直接访问文件持有的页帧；程序要求共享映射时，再把已有数据交给页缓存，让映射和后续读写使用同一份内容。

### LoongArch 的 musl 调度接口

musl 1.2.5 的四个调度接口直接返回 `ENOSYS`，应用还没进入内核就失败了。我们从源码构建带 Linux 调度补丁的 LP64D 解释器，按 [ELF 指定的解释器路径](architecture/boot.md#loongarch-动态解释器)装载，避免向所有进程强制预加载兼容库。glibc 程序继续使用自己的解释器，静态链接程序不受这项改动影响。

接口能进入内核，不代表已完整实现 Linux 的调度语义。例如，[调度实现](../kernel/src/syscall/task/schedule.rs)中的 `sched_getscheduler` 仍固定返回 `SCHED_RR`，不能据此判断某个线程实际采用的调度策略。

### 调度延迟

就绪检查和等待中断之间存在时间窗口。在支持屏蔽中断唤醒的目标上，[空闲任务](architecture/process.md)在同一段关中断、禁止抢占的区域内完成最终检查和等待。这个选择依赖平台的唤醒语义，后文的历史评测早于该改动。

## 回归验证

本地开发时，我们把“快速找到失败”和“按竞赛顺序复现”分成两次实验。[分片扫描](testing/parallel-testing.md)让同架构的多个快照实例复用一次构建，缩小可疑用例范围。若故障依赖于前序程序留下的资源状态，新虚拟机可能掩盖问题。此时按[竞赛前序](testing/execution.md#ltp-验证入口)运行到目标用例，并核对它之前的输出。

在客体内，独立的 [LTP Runner](tools/ltp-runner.md) 给每个程序设置时限，记录真实退出状态和进程清理结果；在宿主机上，[xtest](tools/xtest/README.md) 把断言、覆盖缺口和原始日志位置关联到具体源码与环境。开发者可以读中文摘要，AI 助手按同一轮的 JSON 定位日志，审阅者再从原文核查结论。比赛构建与运行均可独立于宿主工具完成。

## 评测结果与限制

LoongArch 在切换地址空间时刷新用户 TLB。基于 ASID 的优化在压力测试中出现回归，已于 [`d969bac7`](https://github.com/laipuran/StarryOS/commit/d969bac76cb653a78839d30b832265eb46360c91) 撤回。

[12 月 25 日 22:19 提交的官方评测快照](https://github.com/laipuran/StarryOS/blob/7c1d323111b041759d0abfa23ec7b7cf0fd1883e/docs_cn/testing/contest-results.md)以 `d969bac7` 为提测基线。平台总分为 2722.332218866067，四组 `basic` 各 102 分、`busybox` 各 54 分，LA musl 的 `cyclictest` 为 0 分。本地通过的四项 `cyclictest` 使用 LA glibc，两组结果不能直接比较。平台未显示提交哈希，实际加载的 ELF 也未核实。

覆盖范围还有两项限制：

- 测试盘里有会长时间阻塞的程序。为给两个 libc 都留出执行时间，[LTP 执行器](tools/ltp-runner.md)按文件名排序后串行执行共同清单，超时后清理进程组和同会话后代，无法确认清理完成时停止。自行执行、单项超时与组内筛选的合规性仍待赛事方确认。全量路径和竞赛路径的复现方式见执行器设计。
- 该轮清单请求 792 项，每组有 788 项评分。两架构的串口日志都在 musl 第 520 项达到 1 MB 上限。日志截断只说明后续输出不可见；平台缺少的四项也无法据此判定通过或失败。最新一轮见[官方评测记录](testing/contest-results.md)，本地结果另见[集成评测](testing/local-test-results.md)。

## 第三方来源与许可

StarryOS 自身源码沿用 [Apache-2.0](../LICENSE)，原始贡献者及版权声明见 [NOTICE](../NOTICE)。竞赛分支沿用并修改了上游内核、启动脚本和构建流程。第三方组件分别适用其包清单、许可文件和文件头中的条款。内核、用户态执行器和宿主机验证工具分别由 [Cargo.lock](../Cargo.lock)、[runner/Cargo.lock](../runner/Cargo.lock) 和 [tools/xtest/Cargo.lock](../tools/xtest/Cargo.lock) 记录依赖。

下表按用途列出源码基线相对[首次离线导入 `00b008ab`](https://github.com/laipuran/StarryOS/tree/00b008abbc0c98a8f96f672664d4b66e3c58a9a9/vendor)修改了源码的 22 个 Rust 包。链接指向仓库内对应版本的包清单，便于核对作者、来源和许可。其余离线包可在 [vendor](../vendor/) 按包名和版本查找，其中也包含构建工具、标准库和其他目标平台的依赖。

| 使用位置 | 涉及的上游组件 |
| --- | --- |
| 内存分配和对象槽位 | [axalloc](../vendor/axalloc-0.3.0-preview.2/Cargo.toml)、[axallocator](../vendor/axallocator-0.2.0/Cargo.toml)、[bitmap-allocator](../vendor/bitmap-allocator-0.2.1/Cargo.toml)、[flatten_objects](../vendor/flatten_objects-0.2.4/Cargo.toml) |
| 虚拟地址区间查找与堆扩展 | [memory_set](../vendor/memory_set-0.4.1/Cargo.toml) |
| 启动、架构和页表 | [axruntime](../vendor/axruntime-0.3.0-preview.2/Cargo.toml)、[axcpu](../vendor/axcpu-0.3.0-preview.8/Cargo.toml)、[axplat-loongarch64-qemu-virt](../vendor/axplat-loongarch64-qemu-virt-0.3.1-pre.6/Cargo.toml)、[page_table_entry](../vendor/page_table_entry-0.6.1/Cargo.toml)、[page_table_multiarch](../vendor/page_table_multiarch-0.6.1/Cargo.toml) |
| 文件系统和挂载 | [axfs-ng](../vendor/axfs-ng-0.3.0-preview.2/Cargo.toml)、[axfs-ng-vfs](../vendor/axfs-ng-vfs-0.1.1/Cargo.toml)、[axfatfs](../vendor/axfatfs-0.1.0-pre.0/Cargo.toml)、[lwext4_rust](../vendor/lwext4_rust-0.2.0/Cargo.toml) |
| 任务、同步和事件通知 | [axtask](../vendor/axtask-0.3.0-preview.2/Cargo.toml)、[axsync](../vendor/axsync-0.3.0-preview.2/Cargo.toml)、[axpoll](../vendor/axpoll-0.1.2/Cargo.toml) |
| ELF 装载、进程和信号 | [kernel-elf-parser](../vendor/kernel-elf-parser-0.3.4/Cargo.toml)、[starry-process](../vendor/starry-process-0.2.0/Cargo.toml)、[starry-signal](../vendor/starry-signal-0.3.0/Cargo.toml) |
| 套接字和协议栈 | [axnet-ng](../vendor/axnet-ng-0.3.0-preview.2/Cargo.toml)、[starry-smoltcp](../vendor/starry-smoltcp-0.12.1-preview.1/Cargo.toml) |

`memory_set` 0.4.1 来自 [ArceOS 的 axmm_crates](https://github.com/arceos-org/axmm_crates)，包清单提供 GPL-3.0-or-later、Apache-2.0 或 MulanPSL-2.0 三种许可选项。我们增加了自高地址向下查找空闲区间的算法，以及扩堆时判断、合并相邻映射的接口。

LoongArch 的动态解释器另用 [musl 1.2.5 源码](https://musl.libc.org/releases/musl-1.2.5.tar.gz)构建（MIT，完整许可和例外见[源码包](../third_party/musl-1.2.5.tar.gz)内的 `COPYRIGHT`）。[调度补丁](../third_party/musl-sched.patch)由 Stefan Nickl 编写，取自 [Buildroot `0437884e`](https://github.com/buildroot/buildroot/commit/0437884e2dd1d321f366c14999ca49c1b74b7286)。[构建脚本](../scripts/build-musl.sh)校验这两份输入，并在生成的解释器中保留版权说明。四个接口的改动见[离线依赖](development/README.md#离线依赖)。

`lwext4_rust` 的包清单声明 GPL-2.0，附有 [GPLv2 文本](../vendor/lwext4_rust-0.2.0/LICENSE.GPLv2)。其封装的 [lwext4](https://github.com/gkostka/lwext4) C 源码另有[许可说明](../vendor/lwext4_rust-0.2.0/c/lwext4/LICENSE)及逐文件版权声明。`axcpu` 的 [RISC-V 用户内存复制例程](../vendor/axcpu-0.3.0-preview.8/src/riscv/user_copy.S)沿用上游对 Linux v6.16 `arch/riscv/lib/uaccess.S` 的参考说明。

上游沿用的[帧缓冲设备类型定义](../kernel/src/pseudofs/dev/fb.rs)在源码中注明来源为 [Tangzh33/asterinas](https://github.com/Tangzh33/asterinas)。该引用的范围是设备类型定义。本文原创内容采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.zh-hans)，署名为武汉大学又是内核队。

## AI 工具使用说明

两位队员分别使用 OpenCode 和 Oh My Pi（omp）作为 AI 编程助手，参与内核开发、性能优化和回归验证等工作。

本报告整理时使用的客户端版本为 OpenCode v2.6.7 和 omp v19.8.14。前期工具版本未单独记录。下表根据队员说明和可核实的开发记录列举交互方式，未统计全项目的代码生成和人工修改比例。

| 环节 | 模型 | 交互方式和判断依据 |
| --- | --- | --- |
| 前期验证工具与内核修复 | `gpt-6.3-astra`、`gpt-6-luna` | 队员在 [xtest](tools/xtest/design.md) 的设计和实现中使用两个模型讨论测试流程、辅助编写工具代码，也使用它们分析 LTP 用例失败并辅助修改内核。 |
| 代码实现与修订 | `deepseek-v4.1-flash` | 要求实现 ext4 普通文件同步后跨关闭、重开复用干净页，保留实际写回和下层同步。复核时指出共享可写映射在写盘期间可能继续修改页面，要求调整回调顺序，并保留写回失败时的缓存页。 |
| 性能实验 | `deepseek-v4.1-flash` | 指定轮转调度时间片作为变量，要求比较 `iozone` 表现和阻塞唤醒延迟；收益相近时优先考虑较短时间片，检查公平性风险。 |
| 回归定位 | `deepseek-v4.1-flash` | 针对共享内存超时，要求固定容器和测试盘快照，先单项复现，再检查同族共享内存用例，分别报告复现频率、证据和仍未验证的组合。 |
| 集成验证 | `deepseek-v4.1-flash` | 指定候选补丁和测试条件，要求核对 ELF、运行网络测试和回归探针。评审发现风险时暂停验收，保留已有结果，修订候选后重新验证。 |
| 参赛材料 | `gpt-6.3-astra` | 根据赛事章程和技术方案检查材料，阅读源码、提交历史和已有评测记录，生成本报告初稿并整理文档入口及许可说明。 |
