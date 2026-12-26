# StarryOS · 又是内核

武汉大学 · 2026 年全国大学生计算机系统能力大赛 · 操作系统设计赛中西部与华南区域赛 · OS 内核实现

[设计与分析报告](docs_cn/design.md) · [快速入门](docs_cn/getting-started/README.md) · [官方评测记录](docs_cn/testing/contest-results.md) · [文档目录](docs_cn/README.md) · [English](README.en.md)

我们在 [StarryOS](https://github.com/Starry-OS/StarryOS) 的 Rust 宏内核上开发，用同一份源码支持 RISC-V 64 和 LoongArch64，在两个架构上分别运行 musl 和 glibc 用户程序。

**当 AI Agent 可以并行提出多个补丁，队员凭什么决定哪一个值得合入？** 比赛得分能告诉我们这一版跑得怎样。下一位维护者还需要知道：哪个行为得到了验证，测试覆盖了哪些条件，什么证据会让我们撤回改动。我们把这些问题做进了内核回归工具和日常审阅流程。

## 三次决定

**退出码是 0，仍然保留两项跳过。** [一次 RV musl 回归](https://github.com/laipuran/StarryOS/issues/95)中，27 个程序都以 0 退出，但 `waitpid01` 因资源限制跳过了两条涉及 core dump 的检查。如果助手只读取进程状态，这个缺口就会消失。现在 [xtest 逐项判定](tools/xtest/src/model.rs)，分别保留通过、跳过、未启动和未完成等结果，审阅者可以回到原始断言。

**四种组合都通过，只验收 `timerfd` 的创建语义。** [这次修复](https://github.com/laipuran/StarryOS/issues/125)让非法参数被拒绝，并保留描述符标志。每个组合的两个目标用例分别有 2 条和 6 条 `TPASS`。这些断言没有验证设时、取时或到期通知。把验收边界写清楚，下一位开发者就知道还要测什么。

**一项优化在压力下出错，我们撤回了它。** LoongArch 的 ASID 优化试图减少地址空间切换时的 TLB 刷新。无压力测试通过，`hackbench` 加压后出现栈损坏提示。[对照实验](https://github.com/laipuran/StarryOS/issues/308)只撤回这一项，连续两轮 LA glibc 分片的四项测试均恢复成功，随后又按竞赛顺序复测。我们据此[撤回优化](https://github.com/laipuran/StarryOS/commit/d969bac76cb653a78839d30b832265eb46360c91)，保留对底层原因的疑问。

## 让一次验证可以交给另一个人或 Agent

一份补丁从开发工作树进入主线，提交号可能变化；同一提交上也可能存在不同的未提交修改。以 `timerfd` 为例，在包含 [PR #148](https://github.com/laipuran/StarryOS/pull/148) 开发分支 `fix/rv-125-timerfd` 和主线历史的仓库中，可以直接核对测试提交和合入提交：

```sh
git rev-parse '1a03b9a5^{tree}' '4c14b46d^{tree}'
```

两行都是 `c3143e702f5c8e8130901422dc83ecbe81ff3aed`，说明两个提交记录的文件树相同。要复核当时实际运行的程序，还要核对工作树补丁、构建环境、测试盘和加载的 ELF。我们用 [xtest](docs_cn/testing/xtest.md) 关联这些输入与断言，让队员能独立复核助手的结论，也让下一次会话能从失败处继续。

## 内核设计与取舍

| 问题 | 实现与验证 |
| --- | --- |
| 两个进程同时写管道，记录会不会交错？ | 在缓冲区锁内判断短写容量，用[并发探针](tests/probes/pipe-atomicity.c)检查写入内容、错误码和扩容唤醒。 |
| `fork` 后立即写内存，如何减少写时复制缺页？ | [地址空间克隆](kernel/src/mm/aspace/mod.rs)为每次 `fork` 设置共享的预拷贝预算，把额外复制量限制在 64 KiB 内。 |
| 关闭再打开文件，何时可以复用缓存？ | [ext4 缓存路径](vendor/axfs-ng-0.3.0-preview.2/src/highlevel/file.rs)区分写回成功、写回失败和对象失效，避免把失败当作干净页复用。 |
| 回环发送返回后，发送方改写缓冲区怎么办？ | 为满足条件的 TCP/UDP 传输[固定页帧并收紧写权限](kernel/src/mm/zc.rs)，发送方再次写入时触发写时复制。 |

沿着一次系统调用阅读[内核架构与团队改动](docs_cn/architecture/README.md)，或查看[设计报告](docs_cn/design.md)中的内存管理、调度和评测分析。

## 开发者与 AI 共用的验证流程

队员先约定目标断言、允许修改的范围和停止条件，再让助手在独立工作树上实验。双方通过同一套 `just` 命令调用宿主工具。默认输出便于人读，`--json` 让助手按用例定位失败行，无需把整份串口日志塞进对话。交接时保留首个失败和未测范围，由审阅者判断证据是否足够。

```mermaid
flowchart LR
    A[用例与预期断言] --> B[宿主机 xtest]
    B --> C[固定容器构建]
    C --> D[串行 Runner]
    C --> E[独立 QEMU 分片]
    C --> F[自定义探针]
    D --> G[日志与断言]
    E --> G
    F --> G
    G --> H[人工复核与 PR]
```

[本地分片](docs_cn/testing/parallel-testing.md)让多个 QEMU 快照实例同时排查不同用例。若错误依赖执行顺序，就回到同一客体按前序复现。[LTP Runner](docs_cn/testing/ltp-runner-design.md) 在客体内串行监督测试，宿主 `xtest` 不参与线上评测。完整示例见[一次管道修复如何交接](docs_cn/development/verification.md)。

## 构建和运行

在仓库根目录用 VS Code 打开 [Dev Container](.devcontainer/devcontainer.json)，或按[开发环境说明](docs_cn/development/workflow.md#开发环境)准备开发镜像。以下命令在开发容器中执行：

```sh
just doctor
make all
just images rv
just test rv ltp:musl:open10
```

比赛入口 `make all` 从仓库内的依赖源码构建 `kernel-rv`、`kernel-la` 和执行器辅助盘。两个内核都是 QEMU 直接加载的 ELF。`just images rv` 需要联网下载公开盘；最后一条只运行一个用例。LoongArch 对应的架构参数为 `la`。

## 来源与许可

StarryOS 源码沿用 [Apache-2.0](LICENSE)，原始贡献者见 [NOTICE](NOTICE)。第三方组件保留各自许可；本队原创的中文竞赛文档采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.zh-hans)。详见[第三方来源与许可](docs_cn/design.md#第三方来源与许可)和 [AI 工具使用说明](docs_cn/design.md#ai-工具使用说明)。
