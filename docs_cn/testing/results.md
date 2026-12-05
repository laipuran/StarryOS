# StarryOS 测试用例结果

## 复现范围

- 内核源码：`4e229923`，Rust `nightly-2025-05-20`。
- 测试盘：[pre-20250615](https://github.com/oscomp/testsuits-for-oskernel/releases/tag/pre-20250615) 的 RV / LA EXT4 镜像，见[下载与运行说明](README.md)。
- 验证日期：2026-12-04。固定 Dev Container 内使用 QEMU 10.0.2、1 GiB、单核、VirtIO PCI 网卡和块设备、`-snapshot`。
- 矩阵在临时构建副本中为 init 加了本地用例列表入口，串行调用测试盘原始程序；内核实现与测试盘未修改。过滤入口为 `just test <rv|la> <testcode过滤器>`，单个过滤组最长运行 30 分钟。
- LA 定向复测：固定 Dev Container、同一公开盘和 QEMU 配置，直接加载修正后的竞赛 ELF。分片运行 `20261205-092051-238756` 共 14 项、并发上限 2，普通脚本时限 55 秒、LTP 时限 23 秒；另做了少量缩小规模的基准检查。逐项证据见[本地测试状态](local-test-results.md)。
- 本页维护当前仍需处理的测试发现和覆盖缺口；失败项经验证修复后从清单移除。

## RV / LA 测试脚本 checklist

两张测试盘各有 12 种脚本；每种脚本在 musl 和 glibc 目录各有一份，即每架构 24 个脚本文件、RV 与 LA 共 48 个文件。下表的 `[x]` 表示本轮已执行或已确认到当前状态，不代表该脚本所有内部断言通过。`过滤器 rc=0` 仅表示脚本正常结束；只有日志明示时才记为具体用例通过。

| 脚本 | RV 状态 | LA 状态 | 当前发现的问题／结论 |
|---|---|---|---|
| `basic_testcode.sh` | [x] 双 libc 的挂载和卸载通过 | [x] 双 libc 的挂载和卸载通过 | 含 VFAT 后端和 LA 启动修复的组合：真实分区标记挂载后可读、卸载后不可见；未重跑其余 basic 的官方检查器。 |
| `busybox_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] musl/glibc 都结束，各有 55 条 `success` | RV glibc 有 robust-list `BadAddress` 日志但无对应 `FAIL`。 |
| `cyclictest_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] glibc 四项通过；musl 四项因测试盘调度接口失败 | 两组都正常结束并停止了 hackbench；musl 失败原因见下文。 |
| `iozone_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 两种 libc 的缩小规模写读检查均完成并输出数据 | LA 未复测赛题四进程配置，不推断完整吞吐结果。 |
| `iperf_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 双 libc 各六项报告 success | LA 复测覆盖单流、并发和反向的 TCP / UDP。 |
| `libcbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `libctest_testcode.sh` | [x] musl 未见 `FAIL`；glibc 有 45 条失败、24 个不同样例 | [x] musl 217 项通过；glibc 143 项已启动、30 次失败，整组超时 | glibc 的 Locale/宽字符、stdio、正则、pthread 等问题仍存在，见下文。 |
| `lmbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 默认自动标定的缩小规模检查超时，Linux 的 LA 用户态对照同样超时 | 仅设置 `ENOUGH=10000` 即可在 StarryOS 两种 libc 上完成缩小规模的 `null`、`read` 测量；不计作原组通过。 |
| `ltp_testcode.sh` | [x] 部分运行至 `cgroup_fj_proc` 后达到 30 分钟上限 | [x] 双 libc 的 `open10`、`access01`、`fs_bind08.sh`、`fs_bind09.sh` 定向通过 | RV 有 `TFAIL` 65、`TBROK` 24、`TCONF` 61；两架构仍仅有部分覆盖。 |
| `lua_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `netperf_testcode.sh` | [x] 两组历史成功，修复后 musl 五项均报告 success | [x] 双 libc 各五项通过；musl 原脚本连跑三次 | `enable_enobufs` 在 RV 及 LA 日志中仍有 errno 92 提示，但各段均明确报告 success。 |
| `unixbench_testcode.sh` | [x] musl 遇到 `sort.src` 缺失、`Bad wait status: 0xfc00` 后超时；glibc 未运行 | [x] 过滤器 rc=0 | RV 结果不完整；LA 过滤器正常结束，但没有保存各项基准断言的独立统计。 |

RV 的全量脚本未运行到 UnixBench glibc 和集成 LTP。LA 的 glibc `libctest`、完整 `lmbench` 和全量 LTP 覆盖仍不完整。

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

RV LTP 过滤结果不完整：到外层 30 分钟上限时运行至 `cgroup_fj_proc`。当时已记录 107 个用例相关输出条目：`TPASS` 246、`TFAIL` 65、`TBROK` 24、`TCONF` 61；`access01` 和 `alarm03` 还分别出现用例内部超时。有 `TFAIL` 的样例为 `accept03`, `access01`, `bind01`, `bind02`, `bpf_map01`, `bpf_prog03`, `capget01`, `capget02`, `capset01`, `capset03`, `capset04`。

- `access01`：权限检查断言失败并出现内部超时。
- `accept03`、`bind01`、`bind02`：socket/文件描述符 errno 或 bind 行为与预期不同；`bind04/05` 还因 UNIX socket 路径问题报告 `TBROK`。
- `bpf_map01`、`bpf_prog03`：分别涉及 map 查询结果和无效程序验证；部分 BPF 测试受缺失接口或 `/proc/sys/kernel/tainted` 影响。
- `capget01/02`、`capset01/03/04`：涉及 capability 版本、PID errno 与权限检查。
- `adjtimex01/02/03` 因 `ENOSYS` 中断；`access04`、`acct01` 的准备过程受 ext2 镜像空间限制影响。另有无法读取 kernel config、缺少工具或功能的 `TCONF`，应与断言失败区分。

**下一步排查：**用 `just test rv ltp:<用例>` 分别复现代表性权限、socket、BPF 和 capability 用例；先区分断言失败与缺工具、kernel config、镜像空间等测试环境中断，再恢复未覆盖的后续 case。

### LA

- **测试制品：**公开 LA musl 的 `cyclictest` 在 StarryOS 和 Linux 的 LA 用户态仿真中均报 `unable to get scheduler parameters`。盘内 musl 的三个调度函数在用户态直接返回 `ENOSYS`，未触发对应 syscall；容器交叉工具链与上游 musl 也保留这些 stub。需由测试制品提供方重新构建调用 Linux 调度接口的版本，再验证完整周期测试。
- **glibc `libctest`：**公开盘 55 秒基线启动 143 项、完成 142 项，其中 112 条 `Pass!`、30 条 `FAIL`。用[本地镜像生成脚本](README.md#la-glibc-测试盘补充依赖)补齐资源后，`mbc` 两变体及动态 `fgetwc_buffering`、`pthread_cancel`、`string_memmem` 定向通过；动态 `sem_init`、`pthread_exit_cancel` 也通过。Linux 上用 QEMU 用户态运行相同 LA 程序时，仍复现静态 `fgetwc_buffering` 段错误、动态 `setvbuf_unget` 超时，以及 `pthread_cancel_points`、`clocale_mbfuncs`、`strftime`、`fscanf`、`fwscanf`、`fnmatch`、两种正则、`dn_expand_*`、`daemon_failure` 和 `strtol` 的断言失败。完整公开组仍未复测；少量 robust-list `BadAddress` 是退出日志，未观察到对应的失败断言。
- **剩余绑定挂载覆盖：**修复两类等待竞态后，`fs_bind08.sh`、`fs_bind09.sh` 在同一轮并发 2、各批次 28 秒上限的 LA 分片中，双 libc 分别通过 29、40 个断言。此前偶有脚本初始化或清理超时；本轮未复现，尚无长期稳定性数据。musl `fs_bind01`–`07`、`11` 和 glibc `fs_bind01` 也有定向通过结果；未全量验证 namespace 用例。
- **LTP 覆盖：**两种 libc 的 `open10` 各 9 个通过断言；未重跑完整组。公开脚本会直接运行测试目录中的辅助文件，`cgroup_fj_common.sh` 不是独立的 `runtest` 用例。`ar01.sh` 的缺工具提示和 `binfmt_misc01/02` 的 `TCONF` 属于各自的测试前置条件；不要把这些提示或分片进程退出码当成内核断言结果。
