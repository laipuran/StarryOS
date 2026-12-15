# StarryOS 测试问题与覆盖缺口

[官方评测](contest-results.md)记录平台回分，[本地集成结果](local-test-results.md)记录公开盘上的执行情况。下文默认流程使用 `5d0c0731`、固定 Dev Container、QEMU 10.0.2、1 GiB 单核和[公开盘快照](README.md)。平台实际加载的 ELF 与本地构建是否一致尚未核实。

## 默认流程中断

| 范围 | 关键证据与影响 | 下一步 |
| --- | --- | --- |
| RV musl LTP | 平台明细与本地前 241 项名称、顺序一致，均止于 `cve-2017-17052`。本地该项通过，但监控组在 `KILL` 后 0.1 秒仍存在，Runner 停组。平台停在此处的原因未知。 | 有界复查候选已在第 4 次等待后确认清组。继续定位候选在第 534 项 `fork_exec_loop` 期间内存不足、调度脚本未记录状态即返回的原因（`T-20261214-009`、`T-20261214-013`）。 |
| LA musl LTP | 本地 `chroot04` 输出失败汇总后超过 31 分钟没有退出状态或限时事件。短序列可继续，尚未确定阻塞位置。 | 再次停滞时采集客体任务、计时器和等待状态，区分用例退出与监控等待（`T-20261214-012`）。 |
| LA 计时器确认 | 诊断中 `fanotify01` 状态 2，两个进程组已消失，但 watcher 返回 1，缺少计时器状态。另一次内存不足时也出现 `watch_failure`，尚未确认同因。 | 区分计时器异常退出、取消未确认和状态写入失败（`T-20261214-009`）。 |
| LA 管道关闭 | 公开盘 `basic/pipe` 偶发输出完整消息后停滞。写端在关闭状态可见前唤醒读端，读端可能重新等待 EOF。 | 候选已通过 LA 短循环，仍需验证共享路径在 RV 和默认流程中的表现。尚无证据表明 LTP 停滞同因（`T-20261215-001`）。 |

两架构本地默认流程均未进入 glibc LTP 和 UnixBench。公开盘的两个 libc 目录还缺少 UnixBench 所需的 `sort.src`；先核对测试产物和脚本工作目录，再确认完整覆盖。

## 平台与本地差异

- **LA 后续测试组：**平台 `5d0c0731` 的 `lmbench`、`lua`、`netperf` 和 LTP 均为零分。当时 `lmbench` 排在其余三组之前；需从平台串口确认最早缺少输出的测试组，区分未执行、运行中断和评分解析。公开盘 `lmbench` 默认标定在 StarryOS 和 Linux 上都曾超时；[缩小标定规模的诊断](README.md#la-lmbench-局部诊断)不能证明完整脚本通过。按[当前默认顺序](README.md)复测时还需核对 LTP 停组是否阻断 `lmbench`（`T-20261209-004`）。
- **LA musl libctest：**平台得分由 215 降至 203。`clocale_mbfuncs`、`pthread_cond_smasher`、`sscanf_long` 的静态和动态样例均失分，另有 6 个动态样例失分。需核对原始输出，确认这些样例是否执行及首个失败位置。
- **RV musl `clock_nanosleep02`：**本地默认流程 7 项计时断言均通过，平台为 0/7。需核对平台计时输出和运行条件。LA 平台无对应明细，短睡眠修复的线上效果仍未验证。
- **LA musl cyclictest：**公开盘四项均报 `unable to get scheduler parameters`。盘内 `libc.so` 的调度包装函数直接返回 `-ENOSYS`，未进入内核。需在独立测试环境中对照修正后的 musl。

## 尚未解决的功能问题

以下线索来自公开盘，部分尚未在当前版本复验。单项失败与平台失分的对应关系需分别核实。

| 范围 | 证据与排查方向 |
| --- | --- |
| 进程等待 | `waitpid01` 间歇性将预期的信号退出读为正常退出 0，基线也能复现。核对信号送达与退出状态发布顺序（`T-20261214-006`）。 |
| 网络接口 | `recv01`、`recvfrom01`、`sendto01` 在连接成功后仍有接收标志、地址参数与发送错误码断言失败。需在 UDP 更新后的版本逐项对照 Linux。 |
| 向量写入 | `pwritev201` 的 `offset=-1` 在 RV 双 libc 和 LA glibc 返回 `EINVAL`，预期写入 64 字节；LA musl 通过。需核对当前文件偏移语义，非零 flags 未覆盖（`T-20261210-002`）。 |
| 权限与子进程 | RV musl `capset04` 本地同时出现成功、失败和信号中断，需核对子进程等待与信号路径（`T-20261207-004`）。特权端口绑定还需验证 UID 变化与 capability 状态同步（`T-20261206-004`、`T-20261207-008`）。 |
| BPF | 当前占位 fd 不能证明 map 操作或程序校验正确。需明确支持范围并验证实际返回语义（`T-20261207-005`、`T-20261207-006`）。 |
| POSIX 定时器 | `clock_settime03` 依赖 `timer_create` 和绝对时间 `timer_settime`，需在跨越 2038 年边界时收到到期信号。尚无 POSIX 定时器实现，不能仅凭设时成功判定通过（`T-20261209-006`）。 |
| 实时时钟 | `gettimeofday01` 在 LA 双 libc 中有一项坏地址未返回 `EFAULT`，需核对第二参数 `tz` 的写回。实时时钟跳变后，已入队的绝对睡眠和 futex 等待仍按原截止时间唤醒，需验证并支持重新计时（`T-20261209-006`）。 |
| 测试环境 | `access04`、`acct01` 准备阶段受 ext2 镜像空间限制。复测前核对剩余空间、工具和内核配置，区分环境跳过与断言失败。 |

### glibc libctest

RV 日志显示 UTF-8 locale 不可用，LA 公开盘还缺少动态 `pthread_cancel` 所需的 `libgcc_s.so.1`。先按 [LA glibc 补充依赖](README.md#la-glibc-测试盘补充依赖)核对环境，再区分以下问题：

- **字符与输入输出：**RV 的 `clocale_mbfuncs`、`mbc`、`swprintf`、`strftime`、`fgetwc_buffering` 等需在 UTF-8 环境复测；另有格式化、扫描、正则匹配和 DNS 名称展开失败。
- **线程同步：**RV 的取消、条件变量与 futex 路径出现中止或超时，需核对 robust-list 和错误码。LA 动态 `pthread_cancel_points` 在 Linux 上也有相同断言失败；`pthread_robust_detach` 虽通过，仍有来源未明的 `BadAddress` 日志。
- **文件描述符：**RV `daemon_failure` 预期 `EMFILE`，实际为 `EBADF`，需核对描述符耗尽时的错误路径。
