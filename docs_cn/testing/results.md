# StarryOS 测试问题与覆盖缺口

[官方评测](contest-results.md)记录平台回分，[本地集成结果](local-test-results.md)记录公开盘上的执行情况。默认全量流程使用 `c72ae4f2` 叠加 Unix 数据报候选 `T-20261216-016`。竞赛清单的本地对照使用与 `3f8d79c2` 默认构建一致的产物。两者均在固定 Dev Container 中使用 QEMU 10.0.2、1 GiB 单核和[公开盘快照](README.md)。平台实际加载的 ELF 哈希未核实。

## 默认流程中断

| 范围 | 关键证据与影响 | 下一步 |
| --- | --- | --- |
| RV musl LTP | 本地串行第 1982 项 `shm_test` 在 `shm.rs:434` 触发重复挂接断言。未叠加候选的主线单跑也能复现。该项不在竞赛清单内。 | 核对同一进程多次挂接同段时的地址、计数和回收（`T-20261217-002`）。 |
| LA musl LTP | 本地串行第 1982 项 `shm_test` 到期后报 `leader not reaped`，Runner 停组。未叠加候选的主线定向复现，未见 RV 的断言。 | 定位组长最后的系统调用、锁等待和退出记账，再判断与 RV 的关系（`T-20261217-004`）。 |
| LA 管道关闭 | 公开盘 `basic/pipe` 偶发输出完整消息后停滞。写端在关闭状态可见前唤醒读端，读端可能重新等待 EOF。 | 候选已通过 LA 短循环，仍需验证共享路径在 RV 和默认流程中的表现。尚无证据表明 LTP 停滞同因（`T-20261215-001`）。 |

两架构本地默认流程均未进入 glibc LTP 和 UnixBench。公开盘的两个 libc 目录还缺少 UnixBench 所需的 `sort.src`；先核对测试产物和脚本工作目录，再确认完整覆盖。

## 平台与本地差异

### 竞赛清单在 musl 第 248 项停组

RV、LA 串口均显示 `LTP profile: contest (618 requested)`，启动顺序与 `3f8d79c2` 清单前 248 项完全一致。`futex_cmp_requeue01` 到期后，Runner 尝试终止进程组，随后在 2 秒回收窗口内未取得组长状态，报 `leader not reaped`。`src/init.sh:318–326,368–370` 在 Runner 返回失败时结束流程，因此 glibc LTP、lmbench 和 UnixBench 都未启动。此前 RV 一项、LA 三项到期后均取得了状态并继续执行。

两架构均通过 Test 0–4，随后大量子进程报告 `ETIMEDOUT`，未见 Test 5 的准备完成标记。[LTP 20240524](https://github.com/linux-test-project/ltp/blob/20240524/testcases/kernel/syscalls/futex/futex_cmp_requeue01.c#L83-L119) 要先创建 1000 个等待者并逐个确认睡眠，才会打印标记并调用 `FUTEX_CMP_REQUEUE`。准备超过 5 秒时，早期等待者已可能到期；[组长响应 TERM](https://github.com/linux-test-project/ltp/blob/20240524/lib/tst_test.c#L1557-L1564) 时还要终止独立进程组，可能延迟自身退出。平台未提供内核时间线，无法确认具体耗时。

待核对包含改动的评测版本（`T-20261217-062`）：分别确认 LA/RV 双 libc 的 7 条断言、实际退出状态、无跨项输出和第 249 项 `futex_cmp_requeue02` 的 3 条断言。若仍停组，区分用例到期、组长回收超限和会话清理未完成；进入下一项不代表本项通过。

### musl 分差与其他测试组

- **LTP 分差：**两架构评分范围相同。LA 多出的 206 分来自 `access01`（199）、`confstr01`（4）、`clock_nanosleep02`（2）和 `clock_gettime04`（1）。RV `access01` 串口有 `waitpid` 返回 `EINTR`、`TBROK` 和后续 `ENOENT`，退出 2，平台记 0/0；LA 为 199/199。需核对 RV 信号重启与资源清理时序。
- **LA musl cyclictest：**公开盘四项均报 `unable to get scheduler parameters`。盘内 `libc.so` 的调度包装函数直接返回 `-ENOSYS`，未进入内核。需在独立测试环境中对照修正后的 musl。

## 尚未解决的功能问题

以下线索来自公开盘，部分尚未在当前版本复验。单项失败与平台失分的对应关系需分别核实。

| 范围 | 证据与排查方向 |
| --- | --- |
| 进程等待 | `waitpid01` 间歇性将预期的信号退出读为正常退出 0，基线也能复现。核对信号送达与退出状态发布顺序（`T-20261214-006`）。 |
| RV glibc `clock_getres01` | 外部日志摘要报告 waitpid EINTR、11 条 TPASS 后状态 139；原始串口日志尚未取得，首个故障 PID/TID、139 来源和根因未验证。候选 `ed9af5bf` 与对照 `b63bcba4` 在固定容器、RV 公开盘快照、1 GiB 单核下各 5 轮均通过原四项批次；诊断观察到带 `SA_RESTART` 的 SIGUSR1 后 wait4 内部选择重启，但未复现故障。下一步取得原始日志并定位首个异常与清理顺序，再决定定向复现（`T-20261216-010`）。 |
| 网络接口 | `recv01`、`recvfrom01`、`sendto01` 在连接成功后仍有接收标志、地址参数与发送错误码断言失败。需在 UDP 更新后的版本逐项对照 Linux。 |
| 向量写入 | `pwritev201` 的 `offset=-1` 在 RV 双 libc 和 LA glibc 返回 `EINVAL`，预期写入 64 字节；LA musl 通过。需核对当前文件偏移语义，非零 flags 未覆盖（`T-20261210-002`）。 |
| 权限与子进程 | RV musl `capset04` 本地同时出现成功、失败和信号中断，需核对子进程等待与信号路径（`T-20261207-004`）。特权端口绑定还需验证 UID 变化与 capability 状态同步（`T-20261206-004`、`T-20261207-008`）。 |
| BPF | 当前占位 fd 不能证明 map 操作或程序校验正确。需明确支持范围并验证实际返回语义（`T-20261207-005`、`T-20261207-006`）。 |
| 实时时钟 | 实时时钟跳变后，已入队的绝对睡眠和 futex 等待仍按原截止时间唤醒，需验证并支持重新计时（`T-20261209-006`）。 |
| 测试环境 | `access04`、`acct01` 准备阶段受 ext2 镜像空间限制。复测前核对剩余空间、工具和内核配置，区分环境跳过与断言失败。 |

### glibc libctest

RV 日志显示 UTF-8 locale 不可用，LA 公开盘还缺少动态 `pthread_cancel` 所需的 `libgcc_s.so.1`。先按 [LA glibc 补充依赖](README.md#la-glibc-测试盘补充依赖)核对环境，再区分以下问题：

- **字符与输入输出：**RV 的 `clocale_mbfuncs`、`mbc`、`swprintf`、`strftime`、`fgetwc_buffering` 等需在 UTF-8 环境复测；另有格式化、扫描、正则匹配和 DNS 名称展开失败。
- **线程同步：**RV 的取消、条件变量与 futex 路径出现中止或超时，需核对 robust-list 和错误码。LA 动态 `pthread_cancel_points` 在 Linux 上也有相同断言失败；`pthread_robust_detach` 虽通过，仍有来源未明的 `BadAddress` 日志。
- **文件描述符：**RV `daemon_failure` 预期 `EMFILE`，实际为 `EBADF`，需核对描述符耗尽时的错误路径。
