# StarryOS 测试用例结果

## 复现范围

- 历史全量基线：内核 `4e229923`、Rust `nightly-2025-05-20`；后续集成和定向结果分别注明范围。
- 测试盘：[pre-20250615](https://github.com/oscomp/testsuits-for-oskernel/releases/tag/pre-20250615) 的 RV / LA EXT4 镜像，见[下载与运行说明](README.md)。
- 全量验证日期：2026-12-04。固定 Dev Container 内使用 QEMU 10.0.2、1 GiB、单核、VirtIO PCI 网卡和块设备、`-snapshot`。代表用例定向回归日期：2026-12-05；使用相同容器、QEMU 与资源配置，并设置 `SNAPSHOT=y`。
- 2026-12-04 全量/分片基线矩阵在临时构建副本中为 init 加了本地用例列表入口，串行调用测试盘原始程序；该轮未修改内核实现与测试盘。2026-12-05 定向复测使用本工作树内核和 `-snapshot` 测试盘。过滤入口为 `just test <rv|la> <testcode过滤器>`，单个过滤组最长运行 30 分钟。
- 2026-12-06 LA/RV 定向回归使用固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`SNAPSHOT=y`，直接启动修正加载地址的竞赛 ELF。只更新逐项重测的结论，不重算历史全量统计或平台分数。
- 本页维护当前仍需处理的测试发现和覆盖缺口；失败项经验证修复后从清单移除。

## RV / LA 测试脚本 checklist

两张测试盘各有 12 种脚本；每种脚本在 musl 和 glibc 目录各有一份，即每架构 24 个脚本文件、RV 与 LA 共 48 个文件。下表的 `[x]` 表示本轮已执行或已确认到当前状态，不代表该脚本所有内部断言通过。`过滤器 rc=0` 仅表示脚本正常结束；只有日志明示时才记为具体用例通过。

| 脚本 | RV 状态 | LA 状态 | 当前发现的问题／结论 |
|---|---|---|---|
| `basic_testcode.sh` | 双 libc 挂载、卸载通过 | 双 libc 各 60/102 断言通过 | VFAT 挂载后可读、卸载后不可见。 |
| `busybox_testcode.sh` | 双 libc 已运行；逐项见本地表 | 双 libc 各 54/55 | 没有 `kill 10` 的同名结果行；动态 PID 的 kill 用例报告 success。 |
| `cyclictest_testcode.sh` | 双 libc 均结束，日志未见 `FAIL` 标记 | glibc 四项 success；musl 四项失败 | LA 的公开 musl 调度包装函数直接返回 `ENOSYS`，不进入内核。 |
| `iozone_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `iperf_testcode.sh` | 双 libc 已执行，逐项见本地表 | 双 libc 六项均报告 success | LA 串行回归的日志明确输出各项 success；未重新测平台分值。 |
| `libcbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `libctest_testcode.sh` | musl 未见 `FAIL`；glibc 有明确失败 | 集成检查器结果：musl 215/220、glibc 177/220 | 按下方区分公开盘缺少依赖、Linux 同样失败和仍需内核定位的用例。 |
| `lmbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 在 musl `latency measurements` 阶段达到 30 分钟上限 | LA 后续 libc 阶段及完整结果未确认。 |
| `ltp_testcode.sh` | 原全量未结束；代表用例已定向复测 | 集成分片仍不完整，定向复测结果见本地表 | 分片结束不代表所有断言通过；仍需逐项区分 `TFAIL`、`TBROK` 和 `TCONF`。 |
| `lua_testcode.sh` | 通过 | 双 libc 各 9/9 | 本地检查器结果；平台尚未用本轮改动重测。 |
| `netperf_testcode.sh` | 双 libc 各测试段报告 success | 双 libc 各测试段报告 success | LA 有 `enable_enobufs` / `getprotobyname` 提示；不能用本地 success 代替平台分值。 |
| `unixbench_testcode.sh` | musl 缺 `sort.src`；glibc 未运行 | musl 缺 `sort.src` | 核对公开盘文件及 `tst.sh` 工作目录。 |

RV 原全量未运行到 UnixBench glibc 和集成 LTP；LA 未完成覆盖主要在完整 `lmbench` 的可比复测、UnixBench 和 LTP。

### 超时与未覆盖项

- 历史并行续跑上限为 8 路 QEMU、每 VM 1 GiB、LTP 批大小 32、LTP 时限 5 分钟、普通脚本时限 30 分钟和 2 GiB 可用内存保护。续跑仅调度前次未完成项，原始日志和清单保存在 `/tmp/opencode/starryos-shards/`：

  | 运行目录 | 选择 shard | 完成 | 超时 | 资源保护停止 | 未运行 | 最低可用内存 |
  |---|---:|---:|---:|---:|---:|---:|
  | `20261204-071936-321850` | 400 | 42 | 13 | 8 | 337 | 1.958 GiB |
  | `20261204-080754-253580` | 704 | 4 | 0 | 8 | 692 | 1.970 GiB |
  | `20261204-084902-835269` | 692 | 22 | 0 | 8 | 662 | 1.992 GiB |
  | `20261204-085502-860357` | 665 | 110 | 6 | 8 | 541 | 1.997 GiB |
  | `20261204-090410-222419` | 541 | 8 | 0 | 8 | 525 | 1.992 GiB |
  | `20261204-092903-502286` | 525 | 6 | 0 | 6 | 513 | 1.986 GiB |
  | `20261204-110043-537466` | 513 | 8 | 0 | 8 | 497 | 1.990 GiB |

  最近一次历史续跑 `20261204-110043-537466` 无其他活动 QEMU，可用内存由 6.845 GiB 降至 2.086 GiB；8 个 LA musl `fs_bind` 分片被停止。**下一步：**用当前内核从该 `results.csv` 显式恢复未启动分片，并保留 2 GiB 硬下限；本轮并发 2 的定向复测未触发资源保护。
- RV `unixbench-musl`：运行输出显示 `./sort.src` 缺失并出现 `Bad wait status: 0xfc00`，之后达到时限；glibc 阶段未运行。下一步先确认测试盘文件是否存在、运行目录是否正确，再复测该过滤组。
- LA `lmbench`：双 libc 的缩小规模 syscall 开销检查在默认标定时超时，Linux 上运行同一 LA ELF 也超时；在 StarryOS 上，仅设 `ENOUGH=10000` 就能测得 `null` 和 `read`。完整脚本仍未验证，固定标定参数的测量不计作原始测试通过。
- RV 和 LA 的 LTP 均为部分结果，分别按下方 LTP 记录继续补齐；当前计数不代表全量 LTP 通过率。

## 当前待处理问题与覆盖缺口

以下列出失败和阻塞的详细证据；各脚本的完成状态以 checklist 为准。模块归类是排查方向，不代表已确认根因。

### RV

`b5667e9` 本地定向重放中，双 libc 的 busybox 各有 55 条 success 标记、cyclictest 四项报告 success、iozone 各有 20 项正吞吐、iperf 六项均有正吞吐、libcbench 各有 27 项正计时，Lua 各 9/9；平台同轮的部分零分未在本地复现。平台原始串口、实际 ELF 和部署评分器仍是未确认的解释边界，不能将本地结果当作平台得分。

`9d0c9ff9` 的 RV LTP 顺序对照中，musl 优先轮只得到 musl 原始分 286，glibc 优先轮只得到 glibc 原始分 314；约 30 分钟观察窗口中均未进入第二 libc，两轮宿主负载未完全对齐。该对照不证明平台限时，也不能据此认为换序后两组都会运行。

`libctest` 中 musl 未见 `FAIL` 标记；glibc 记录 45 次失败执行、涉及 24 个不同样例：

| 排查方向 | 失败样例与日志线索 |
|---|---|
| Locale、多字节与宽字符 | `clocale_mbfuncs`, `mbc`, `swprintf`, `strftime`, `fgetwc_buffering`。日志显示 UTF-8 locale 不可用，codeset 为 `ANSI_X3.4-1968`。 |
| 格式化、扫描与转换 | `fscanf`, `fwscanf`, `sscanf`, `strtol`, `wcstol`, `printf_fmt_n`, `setvbuf_unget`。 |
| glob 与正则 | `fnmatch`, `regex_ere_backref`, `regex_escaped_high_byte`。 |
| pthread、同步与 futex | `pthread_cancel_points`, `pthread_cancel`, `pthread_robust_detach`, `pthread_condattr_setclock`, `pthread_exit_cancel`, `sem_init`。部分用例中止或超时；日志还出现 robust-list 地址错误和 futex 错误码异常。 |
| DNS 名称展开 | `dn_expand_empty`, `dn_expand_ptr_0`。 |
| 文件描述符与 daemon 错误路径 | `daemon_failure` 期待 `EMFILE`，实际得到 `EBADF`。 |

**下一步排查：**先确认测试环境提供 UTF-8 locale，再复查 locale/宽字符类结果；对 pthread/futex 用例分别核查 robust-list、取消、条件变量和 futex 错误路径；针对 `daemon_failure` 对照 fd 资源耗尽时应返回的 errno。

RV LTP 原全量过滤结果不完整：2026-12-04 的运行到外层 30 分钟上限时运行至 `cgroup_fj_proc`，当时记录 107 个用例相关输出条目：`TPASS` 246、`TFAIL` 65、`TBROK` 24、`TCONF` 61；`access01` 和 `alarm03` 还分别出现用例内部超时。2026-12-05 在固定 Dev Container、`MEM=1G SMP=1 SNAPSHOT=y` 下定向复测了权限、socket、capability 代表用例和 `faccessat2` 边界用例；2026-12-06 在官方评测源码版本上修复并验证了 glibc、musl `bind02`。2026-12-07 在官方评测提交复现 `capget02` 负 PID errno 错误；默认分支修复工作树在转换为无符号 PID 前检查负值，glibc/musl `capget02` 均为 5 pass、0 fail，`capset01/03` 与 `capget01` 回归也通过。逐 ABI 断言、errno、内核日志及退出状态见[本地测试结果](local-test-results.md#ltp-glibc)。这些复测已验证并清除了 `access01`、`accept03`、`bind01`、`bind02`、`capget01`、`capget02` 的原断言失败；musl `access01` 的一次内部超时仍未归因。官方 LTP 聚合分为 0，平台未提供单项分数，不能据此认定上述单项是线上失分原因。

原全量失败样例中仍待定向确认的有 `capset04`。BPF 与 adjtimex 已在官方评测提交上完成定向复测，结论如下。

- `bind05` IPv4 loop UDP 后续用例：AF_UNIX 测试通过后，glibc/musl 服务端 `read()` 返回 `ENOTCONN` 并报告 `TBROK`。调查票 `T-20261208-005` 跟踪该独立失败；UNIX pathname 回归结果见[本地测试结果](local-test-results.md#ltp-glibc)。
- `recv01` / `recvfrom01` / `sendto01`：RV/LA 双 libc 在 TCP 未指定目标规范化后越过基线 connect TBROK，仍分别有 2、4、6 项 TFAIL，涉及接收 flags、地址参数和发送错误码；需逐项对照 Linux 与原始输入，见[本地测试结果](local-test-results.md#ltp-glibc)。此前因 connect 中断，基线未覆盖后续断言。
- `pwritev201` 的 `offset=-1` 项：RV glibc/musl 各 0 通过、3 失败，均返回 `EINVAL`（LTP 预期 64）；LA glibc 3 通过、3 失败（三个显式偏移项通过，三个负偏移项返回 `EINVAL (22)`），LA musl 6 通过、0 失败（含三个负偏移项）。显式偏移内容断言已复测通过；当前仅覆盖零 flags。LA 坏 iovec 探针未测，公开 LA 盘中无该探针，现有探针为 RV ELF。结果见[本地测试结果](local-test-results.md#ltp-glibc)与 [musl 结果](local-test-results.md#ltp-musl)。
- 特权 IP 端口的 capability 放行尚不支持：当前 `bind()` 修复只在 effective UID 为 0 时放行。`sys_setuid`、`sys_setreuid` 和 `sys_setresuid` 只更新 UID 字段，不同步 `ProcessData` 的 capability mask；进程初始 effective/permitted mask 均为全 1，`sys_capset` 只约束 effective mask 不超出 permitted mask。因此，直接用 `CAP_NET_BIND_SERVICE`（bit 10）放行会把 UID 降权后残留的 root capability 当作授权。后续需单独设计并测试 UID/capability 状态转换及 `capset` 授权，再增加 capability 持有者绑定特权端口的正向回归；相关工作由工单 `T-20261206-004` 跟踪。
- `bpf_map01`、`bpf_prog03`：官方提交上 glibc/musl 的 `bpf_map01` 均为 5 pass、4 fail；`bpf_prog03` 均为 0 pass、1 fail、1 broken。当前 `bpf` syscall 经 `sys_dummy_fd` 伪造 fd 和成功返回，导致 map 断言假通过，并让 `bpf_prog03` 误报恶意程序已加载，随后因 `SO_ATTACH_BPF` 返回 `ENOPROTOOPT` 中止。用例本身需要 HASH/ARRAY map 操作和指定恶意程序的安全 verifier 拒绝，不要求完整 BPF/JIT/attach 运行时；实现真实支持前需明确 map 对象和 verifier 子集边界。该结果不证明 CVE 漏洞可利用，也不构成安全通过。
- `capset04`：glibc 定向运行通过；musl 输出一条 `TFAIL: capset() succeeded` 和一条 `TPASS: capset() : EPERM`，子进程等待与信号路径由工单 `T-20261207-004` 调查。
- `adjtimex01/02/03`：官方提交上 glibc `clock_adjtime` 与 musl `adjtimex` 均因 `ENOSYS` 中断；六个用例均为 0 pass、0 fail、1 broken。`adjtimex01/02` 未越过保存当前参数步骤；`adjtimex03` 因 `ENOSYS` 未执行无效 mode 检查，泄漏检查未继续。当前时间模块没有 timex 状态和调整接口；需要先定义系统级参数、模式/权限/指针校验及其与墙上时钟的关系，不能仅将 `ENOSYS` 改为成功。
- `access04`、`acct01` 的准备过程受 ext2 镜像空间限制影响。另有无法读取 kernel config、缺少工具或功能的 `TCONF`，应与断言失败区分。
- RV musl `clock_nanosleep02`：固定 Dev Container 下两轮在测试准备阶段超时，未取得计时断言；未含 LA 计时改动的 `92857ec6` 基线复现同一 `TBROK`。下一步定位 LTP 准备进程，不能将其计入睡眠超限；详见[本地结果](local-test-results.md#ltp-musl)。

**下一步：**继续调查 `capset04` 子进程等待与信号路径（工单 `T-20261207-004`）；BPF map、verifier 与 adjtimex 的目标功能子集已分别登记在工单 `T-20261207-005`、`T-20261207-006`、`T-20261207-007`，verifier 依赖 map，adjtimex 依赖 UID/capability 转换工单 `T-20261207-008`。UID/capability 状态转换与特权端口后续授权由工单 `T-20261206-004` 跟踪。先区分断言失败与缺工具、kernel config、镜像空间等测试环境中断，再恢复未覆盖的后续 case；LTP 总分不用于归因上述任一单项。

### LA

- **线上差异：**[已有 LA 平台成绩](contest-results.md)对应 `27615990`，不是本轮代码。默认分支 `daf7bd56` 的 LA 评测模式 ELF（入口 `0x200040`）在本地 QEMU 10.0.2、公开盘上运行至双 libc 的 Basic 结束标记；不能用它判断平台得分。需要同一提交的 `kernel-la`、平台 QEMU 9.2.1 和首个测试组前后的串口输出，才能区分启动、用例执行和评分解析。
- **Basic：**集成检查器双 libc 各 60/102，组内挂载、卸载已成功。归档 LA/RV 的 `test_dup2` 串口片段相同，均输出 `from fd 100`；本地评分差异不能直接归因于 LA `dup2`。应先核对公开检查器对测试标记和输出的解析，再复测剩余断言。
- **Cyclictest musl：**公开盘复测四个子项均报 `unable to get scheduler parameters`。同一盘内 `libc.so` 的 `sched_getparam`、`sched_getscheduler` 和 `sched_setscheduler` 均直接返回 `-ENOSYS`，无 syscall 指令。下一步用单独测试盘验证修正工具链编出的 musl，保持原盘和平台测例不变。
- **Libctest glibc：**公开盘缺少 UTF-8 locale 和动态 `pthread_cancel` 依赖的 `libgcc_s.so.1`，应按 [LA glibc 补充依赖](README.md#la-glibc-测试盘补充依赖)单独复测。比对相同 LA ELF 的 Linux 输出：`pthread_cancel_points` 动态用例同样在非阻塞 `pthread_join` 的退出状态断言失败，不能单独归因于 StarryOS。`pthread_condattr_setclock` 和 `pthread_robust_detach` 的静态、动态探针已经输出 `Pass!`；后者仍有 `BadAddress` 内核日志，尚未确认来源，不等同于测试失败。
- **UnixBench：**公开盘的 `/musl/sort.src`、`/glibc/sort.src` 均不存在；musl 运行日志明确报 `./sort.src` 缺失。原组完整结果仍未验证，先核对赛方测试产物，不在内核中构造输入。
- **LTP：**历史集成结果中 musl/glibc 分别有 465/454 个 `TFAIL`、105/147 个未完成，不从中扣除[定向复测](local-test-results.md)。2026-12-14 RV、LA 默认流程均在 musl 第 175 项 `clone302` 期间触发 `sys_clone3` 切片越界 panic（`clone3.rs:87`），该项无退出状态，glibc LTP 和 UnixBench 未运行。需定向复测并核对参数处理（`T-20261214-007`）。另有 `waitpid01` 报告预期信号退出却读到正常退出 0，基线亦复现，需定位信号与退出状态（`T-20261214-006`）。
- **LA 短睡眠线上覆盖：**当前修复在固定 Dev Container 和 Debian 12 的 QEMU 10.0.2 上不绑核通过双 libc 的 `clock_nanosleep02`、`nanosleep01`。下一步用该修复构建的 `kernel-la` 在评测平台复测，确认平台 QEMU 下的断言和分值。
