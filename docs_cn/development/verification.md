# 开发者与 AI 如何验证一次修复

同一份内核要面对 RISC-V、LoongArch 和两套 libc 的四种组合。开发者可能在一个工作树复现，AI 编程助手在另一个工作树试补丁，最后由队友审阅。仅凭一句“跑过了”无法判断他们测的是哪份代码、哪一条断言。我们的工作流让三方共享命令、输入和可追溯的结果。

## 谁负责哪一步

| 位置 | 职责 | 可以核对的材料 |
| --- | --- | --- |
| 仓库 | [justfile](../../justfile) 给开发者和助手提供同一组入口；[Makefile](../../Makefile) 保留独立的竞赛构建。 | 用 `just --list` 查命令；`make all` 生成两种架构的内核及辅助盘。 |
| 构建环境 | [Dev Container](../../.devcontainer/Dockerfile) 固定基础镜像和工具链。`just judge-build` 在原始比赛镜像内过滤隐藏文件、断网构建。 | [镜像、运行条件与版本差异](workflow.md#开发环境)。宿主 `xtest` 另用 stable Rust。 |
| 宿主机 | [xtest](../../tools/xtest/src/schedule.rs) 组织运行、复核输入和归档。不同工作树的任务通过[资源管理器](../../tools/xtest/src/resources.rs)协调并发。 | 提交、补丁、实际命令、镜像和 ELF 身份，见[证据约定](../testing/README.md#回归证据与交接)。 |
| QEMU 客体 | [LTP Runner](../../runner/src/main.rs) 逐项执行、计时和回收；定向探针通过私有辅助盘进入客体。 | 程序原始输出、退出状态、超时和清理记录。不同入口的覆盖范围见[测试指南](../testing/README.md#ltp-验证入口)。 |
| 复核 | [解析器](../../tools/xtest/src/ltp.rs)划分用例边界，保留断言及其出处。`run` 和 `full` 默认导入本地 SQLite 索引。 | `report` 从运行 ID 或证据目录查原文。索引可重建，保留原件才能复核。 |

## 复核管道短写

历史修复 [`2bd20aa9`](https://github.com/laipuran/StarryOS/commit/2bd20aa949c4cb1c54f6e83ada87c074943bf973)处理了两件事：短写需要足够空间才能提交，扩容后还要唤醒等待空间的写者。下面用当前工具说明如何复核这类改动，示例不预设通过结果。

**先约定一个能推翻修复的现象。** 让管道剩余空间小于一条短记录。非阻塞写应返回 `EAGAIN`，随后读出的字节数和内容应与写前相同。若只检查返回值，就可能漏掉“报告失败但已写入一部分”的错误。[探针源码](../../tests/probes/pipe-atomicity.c)中的 `nonblocking_short_write_atomicity` 同时检查这两点。并发写者测试还能观察记录交错，但线程到达同步屏障并不能证明内核已将它放进等待队列。

**把目标写成可交接的请求。** 例如：

> 在已指定的工作树复核管道短写。先查 `try_write` 和扩容通知，再用现有探针检查 RV musl。若失败，保留第一条失败断言、对应日志行和输入版本，先区分编译失败、客体异常和语义错误。只改管道实现，保持探针和阈值不变。候选通过后复核双架构、双 libc，列出未运行项。

**在宿主机执行。** 按 [xtest 指南](../testing/xtest-guide.md)准备固定容器、宿主依赖和测试盘。基线和候选使用相同命令，分别保存证据。在一次运行结束前保持源码不变。

```sh
just xtest probe rv tests/probes/pipe-atomicity.c --libc musl
```

复核完整矩阵时，下面的命令将结果作为单个 JSON 文档写到标准输出。进度和诊断留在标准错误，自动化调用方应同时保留进程退出码。

```sh
just xtest --json probe all tests/probes/pipe-atomicity.c --libc both
```

**由结果决定下一步。** 从 `data.exit_class` 开始，逐个读取 `data.targets[]` 的 `arch`、`libc`、`assertions.status`、`log` 和 `evidence`。先确认四种组合是否齐全，再查每个目标的编译、启动及探针结果。内置管道探针要求六项结果和最终标记。缺少目标时在交接中列明缺口；编译失败时先查编译日志，不把缺失断言归为内核错误。命令行参数解析失败可能没有 JSON，调用方应保留原始诊断。

## 为什么这套接口适合 AI 协作

- **给出上下文的入口。** [术语表](../../CONTEXT.md)区分提交、有效源码树和实际加载的 ELF；[协作约定](../../AGENTS.md)明确修改范围和停止条件。切换助手或工作树时先核对版本与目标断言。
- **把长日志缩小到可核查的片段。** 定向 LTP 用 `just xtest --json run rv --libc musl ppoll01`。从 `data.attempts[].cases[]` 取得用例、断言计数和日志起止行，按需读回原文。`complete` 只描述覆盖；[历史反例](../testing/xtest.md#验收基准)中 `waitpid01` 退出为 0，却只有两条 `TCONF`。
- **保留失败和未执行项。** [分片恢复](../testing/parallel-testing.md)只补未启动的请求，保留旧目录。顺序相关问题改用串行前序复现；性能对照避开并发争用。助手据此报告可复现条件，队员决定是否扩大回归。
- **把结论交给下一位复核者。** 附上基线、实际补丁、架构和 libc、首条异常与原件位置、实测范围和剩余风险。`xtest` 负责产生证据，队员负责确定设计、检查差异和决定是否提交或合并。实际使用过的模型及工作环节见 [AI 工具使用说明](../design.md#ai-工具使用说明)。
