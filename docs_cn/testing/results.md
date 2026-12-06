# StarryOS 测试用例结果

## 复现范围

- 内核源码：`4e229923`，Rust `nightly-2025-05-20`。
- 测试盘：[pre-20250615](https://github.com/oscomp/testsuits-for-oskernel/releases/tag/pre-20250615) 的 RV / LA EXT4 镜像，见[下载与运行说明](README.md)。
- 全量验证日期：2026-12-04。固定 Dev Container 内使用 QEMU 10.0.2、1 GiB、单核、VirtIO PCI 网卡和块设备、`-snapshot`。代表用例定向回归日期：2026-12-05；使用相同容器、QEMU 与资源配置，并设置 `SNAPSHOT=y`。
- 2026-12-04 全量/分片基线矩阵在临时构建副本中为 init 加了本地用例列表入口，串行调用测试盘原始程序；该轮未修改内核实现与测试盘。2026-12-05 定向复测使用本工作树内核和 `-snapshot` 测试盘。过滤入口为 `just test <rv|la> <testcode过滤器>`，单个过滤组最长运行 30 分钟。
- 本页维护当前仍需处理的测试发现和覆盖缺口；失败项经验证修复后从清单移除。

## RV / LA 测试脚本 checklist

两张测试盘各有 12 种脚本；每种脚本在 musl 和 glibc 目录各有一份，即每架构 24 个脚本文件、RV 与 LA 共 48 个文件。下表的 `[x]` 表示本轮已执行或已确认到当前状态，不代表该脚本所有内部断言通过。`过滤器 rc=0` 仅表示脚本正常结束；只有日志明示时才记为具体用例通过。

| 脚本 | RV 状态 | LA 状态 | 当前发现的问题／结论 |
|---|---|---|---|
| `basic_testcode.sh` | 双 libc 单盘布局 mount 返回 `-19`、umount 未执行；`test_pipe` 输出成功文本 | 双 libc 各 60/102 断言通过 | RV VFAT fixture 下 mount/umount 曾通过；平台 basic 分值中 RV mount/umount 为 0、pipe 为 `1/4`，pipe 分值仍待解释。 |
| `busybox_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 30 分钟超时跳过 | RV glibc 出现 robust-list `BadAddress` 内核日志但无对应 `FAIL` 标记；LA 无完整结果，超时本身不能判定具体用例失败。 |
| `cyclictest_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 原单过滤器 rc=0；并行全量分片 30 分钟超时 | 最新并行日志停在 `start hackbench`；rc=0 不等于每个断言通过。 |
| `iozone_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `iperf_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 原单过滤器 rc=0；并行全量分片 30 分钟超时 | 最新并行日志已连接本地服务但未结束；rc=0 不等于每个断言通过。 |
| `libcbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `libctest_testcode.sh` | [x] musl 未见 `FAIL`；glibc 有 45 条失败、24 个不同样例 | [x] 30 分钟超时；musl 217 个已启动、110 个样例段错误；glibc 17 个已启动、观察到 6 个失败 | Locale/宽字符、stdio/转换、正则、pthread/futex、DNS 展开及 daemon errno；详见下方失败分类。 |
| `lmbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 在 musl `latency measurements` 阶段达到 30 分钟上限 | LA 后续 libc 阶段及完整结果未确认。 |
| `ltp_testcode.sh` | [x] 原全量运行至 `cgroup_fj_proc` 后达到 30 分钟上限；2026-12-05 已定向复测代表用例，逐项结果见[本地测试结果](local-test-results.md#ltp-glibc) | [x] musl 前段启动 106 个 case 后达到 30 分钟上限 | RV 原全量日志有 `TFAIL` 65、`TBROK` 24、`TCONF` 61；LA 105 个 case 状态行中 97 个为 139，并有 `/proc/1258/stat` 缺失错误。均为部分结果。 |
| `lua_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `netperf_testcode.sh` | [x] musl/glibc 的测试段均报告 success | [x] 过滤器 rc=0 | RV 有 `enable_enobufs` 失败提示（errno 92 / `getprotobyname`）及不支持的 ioctl 日志，但各 netperf 测试段报告 success。 |
| `unixbench_testcode.sh` | musl 缺 `sort.src`；glibc 未运行 | musl 缺 `sort.src` | 核对公开盘文件及 `tst.sh` 工作目录。 |

本轮 RV 的全量脚本未运行到 UnixBench glibc 和集成 LTP；RV LTP、LA 的 busybox/libctest/lmbench/ltp 也未完成，因此这些项保持部分或超时状态，不按“通过”统计。

### 超时与未覆盖项

- 并行分片续跑使用 8 路 QEMU、每 VM 1 GiB、LTP 批大小 32、LTP 时限 5 分钟、普通脚本时限 30 分钟和 2 GiB 可用内存保护。三次结果如下；续跑仅调度前次未完成项，原始日志和清单保存在 `/tmp/opencode/starryos-shards/`：

  | 运行目录 | 选择 shard | 完成 | 超时 | 资源保护停止 | 未运行 | 最低可用内存 |
  |---|---:|---:|---:|---:|---:|---:|
  | `20261204-071936-321850` | 400 | 42 | 13 | 8 | 337 | 1.958 GiB |
  | `20261204-080754-253580` | 704 | 4 | 0 | 8 | 692 | 1.970 GiB |
  | `20261204-084902-835269` | 692 | 22 | 0 | 8 | 662 | 1.992 GiB |
  | `20261204-085502-860357` | 665 | 110 | 6 | 8 | 541 | 1.997 GiB |
  | `20261204-090410-222419` | 541 | 8 | 0 | 8 | 525 | 1.992 GiB |
  | `20261204-092903-502286` | 525 | 6 | 0 | 6 | 513 | 1.986 GiB |
  | `20261204-110043-537466` | 513 | 8 | 0 | 8 | 497 | 1.990 GiB |

  `20261204-085502-860357` 启动时没有其他活动 QEMU，可用内存从 7.707 GiB 降至保护线附近；`20261204-090410-222419` 从 7.678 GiB 降至 2.018 GiB，约 75 秒触发保护，停止 VM 后回升至 9.4 GiB。最后一轮被停止的 8 个任务都是 LA musl `fs_bind08.sh` 至 `fs_bind15.sh`。单项隔离运行 `20261204-090628-304094` 中，LA musl `fs_bind08.sh` 在 300 秒后超时，最低可用内存 5.438 GiB，未触发资源保护；日志出现 `timeout need to be >= 1` 和反复读取不存在的 `/proc/450/stat`。`20261204-092903-502286` 改为 6 路时，启动可用内存为 5.667 GiB，宿主同时有两个外部 RV QEMU（RSS 合计约 2.1 GiB）；59 秒后可用内存降至 2.059 GiB 并触发保护。最新 `20261204-110043-537466` 在没有其他活动 QEMU 时以 8 路启动，可用内存从 6.845 GiB 降到 2.086 GiB；被停止的 8 个任务均为 LA musl 后续 `fs_bind` case。**下一步：**采用并发上限 8 的内存自适应调度，从 `20261204-110043-537466/results.csv` 恢复，并保留 2 GiB 硬下限。
- RV `unixbench-musl`：运行输出显示 `./sort.src` 缺失并出现 `Bad wait status: 0xfc00`，之后达到时限；glibc 阶段未运行。下一步先确认测试盘文件是否存在、运行目录是否正确，再复测该过滤组。
- LA `busybox`：过滤组达到 30 分钟上限，现有记录没有确定卡住的子用例。下一步需从完整运行输出定位最后一个活动项，再决定是否拆分定向运行。
- LA `lmbench`：停在 musl `latency measurements` 并达到时限，glibc 阶段未确认。下一步定位具体 latency 子测试的停滞点后复测。
- RV 和 LA 的 LTP 均为部分结果，分别按下方 LTP 记录继续补齐；当前计数不代表全量 LTP 通过率。

## 当前待处理问题与覆盖缺口

以下列出失败和阻塞的详细证据；各脚本的完成状态以 checklist 为准。模块归类是排查方向，不代表已确认根因。

### RV

#### basic 官方分值与本地设备布局差异

2026-12-06 官方 RV basic 中，glibc、musl 各得 89 分；`test_mount`、`test_umount` 均为 0，`test_pipe` 均为 `1/4`，见[平台评测结果](contest-results.md)。本地 VFAT fixture 另挂载带 MBR 的 FAT16 磁盘为 `/dev/vda`，并将测试 EXT4 镜像挂为 `/dev/vdb`；这验证了 VFAT 分区挂载能力，不代表平台启动布局。

赛题说明将无分区表的 EXT4 测试镜像作为总线 0 的唯一测试盘，RV basic 的 mount/umount 用例则指定 `/dev/vda2` 和 `vfat`。使用官方评测源码构建的 ELF，在固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 下仅挂载公开 EXT4 镜像时，glibc、musl 的 mount 均返回 `-19`（`ENODEV`）；umount 的前置 mount 也失败，因此没有调用 umount。该结果与缺少 VFAT 分区设备的布局相符，不能作为内核修复回归证据。平台内部镜像未提供给本地复现，且平台 QEMU 版本与本地不同，仍需以平台实际镜像确认。

同一单盘运行中，glibc、musl 的 `test_pipe` 均输出 `Write to pipe successfully.` 并到达 `END test_pipe`。本地证据不能解释平台为何只计 `1/4`，也不能据此认定内核缺陷。

**下一步：**取得平台实际测试镜像版本或摘要、`test_pipe` 原始串口输出及评分条件，再按相同镜像和 QEMU 环境重放 glibc、musl basic。此前重跑本地 VFAT fixture 时 glibc 测试停在 `test_fork` 后被手动停止，musl 未启动；该次未复核 mount/umount，不覆盖此前 fixture 通过记录。详见[本地测试结果](local-test-results.md)。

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

RV LTP 原全量过滤结果不完整：2026-12-04 的运行到外层 30 分钟上限时运行至 `cgroup_fj_proc`，当时记录 107 个用例相关输出条目：`TPASS` 246、`TFAIL` 65、`TBROK` 24、`TCONF` 61；`access01` 和 `alarm03` 还分别出现用例内部超时。2026-12-05 在固定 Dev Container、`MEM=1G SMP=1 SNAPSHOT=y` 下定向复测了权限、socket、capability 代表用例和 `faccessat2` 边界用例；修复前后的逐 ABI 断言、errno、内核日志及退出状态记录在[本地测试结果](local-test-results.md#ltp-glibc)。这些复测已验证并清除了 `access01`、`accept03`、`bind01`、`capget01` 的原断言失败；musl `access01` 的一次内部超时仍未归因，详见本地记录。

原全量失败样例中仍待定向确认的有 `bind02`、`bpf_map01`、`bpf_prog03`、`capget02`、`capset01`、`capset03`、`capset04`。

- `bind02`：socket 地址绑定行为仍待复现；`bind04/05` 还因 UNIX socket 路径问题报告 `TBROK`。
- `bpf_map01`、`bpf_prog03`：分别涉及 map 查询结果和无效程序验证；部分 BPF 测试受缺失接口或 `/proc/sys/kernel/tainted` 影响。
- `capget02`、`capset01/03/04`：涉及 capability 版本、PID errno 与权限检查。
- `adjtimex01/02/03` 因 `ENOSYS` 中断；`access04`、`acct01` 的准备过程受 ext2 镜像空间限制影响。另有无法读取 kernel config、缺少工具或功能的 `TCONF`，应与断言失败区分。

**下一步排查：**用 `just test rv ltp:<用例>` 定向复现剩余的 `bind02`、BPF 和 capability 用例；先区分断言失败与缺工具、kernel config、镜像空间等测试环境中断，再恢复未覆盖的后续 case。

### LA

- **LA 集成复测：**Basic 双 libc 从 56/102 提升至 60/102；LTP musl/glibc 分别有 465/454 个 `TFAIL`、105/147 个未完成。逐项判定见[本地测试结果](local-test-results.md)。

LA `libctest` 在超时前，musl 启动 217 个样例并报告 110 个不同样例失败，失败输出均为段错误；glibc 启动 17 个样例，已观察到 6 个失败：`clocale_mbfuncs`, `fnmatch`, `fscanf`, `fwscanf`, `mbc`, `pthread_cancel_points`。由于过滤组超时，glibc 结果只代表超时前已观察部分。musl 失败名称按相近模块归类如下：

- Locale、多字节和宽字符：`clocale_mbfuncs`, `mbc`, `fgetwc_buffering`, `iswspace_null`, `mbsrtowcs_overflow`, `strptime`, `strftime`, `swprintf`, `uselocale_0`, `wcsncpy_read_overflow`, `wcsstr`, `wcsstr_false_negative`。
- stdio、格式化、扫描和数值转换：`fdopen`, `fflush_exit`, `fgets_eof`, `fscanf`, `ftello_unflushed_append`, `fwscanf`, `printf_1e9_oob`, `printf_fmt_g_round`, `printf_fmt_g_zeros`, `printf_fmt_n`, `rewind_clear_error`, `scanf_bytes_consumed`, `scanf_match_literal_eof`, `scanf_nullbyte_char`, `setvbuf_unget`, `snprintf`, `sscanf`, `sscanf_eof`, `sscanf_long`, `strtod`, `strtod_simple`, `strtof`, `strtold`, `strtol`, `ungetc`, `wcstol`。
- 字符串、内存与搜索：`basename`, `dirname`, `memmem_oob`, `memmem_oob_read`, `memstream`, `qsort`, `search_hsearch`, `search_insque`, `search_lsearch`, `search_tsearch`, `string`, `string_memcpy`, `string_memmem`, `string_memset`, `string_strchr`, `string_strcspn`, `string_strstr`, `strverscmp`。
- 正则与匹配：`fnmatch`, `regex_backref_0`, `regex_bracket_icase`, `regex_ere_backref`, `regex_escaped_high_byte`, `regex_negated_range`, `regexec_nosub`。
- pthread、信号和同步：`pthread_cancel`, `pthread_cancel_points`, `pthread_cond`, `pthread_cond_smasher`, `pthread_condattr_setclock`, `pthread_exit_cancel`, `pthread_once_deadlock`, `pthread_rwlock_ebusy`, `pthread_tsd`, `pthread_robust_detach`, `sem_init`, `sigprocmask_internal`。
- 网络、DNS、文件与进程接口：`clock_gettime`, `daemon_failure`, `dlopen`, `dn_expand_empty`, `dn_expand_ptr_0`, `getpwnam_r_crash`, `getpwnam_r_errno`, `inet_ntop_v4mapped`, `inet_pton`, `inet_pton_empty_last_field`, `lseek_large`, `socket`, `stat`, `statvfs`, `time`, `utime`。
- 其他运行库与边界用例：`argv`, `env`, `iconv_open`, `iconv_roundtrips`, `lrand48_signextend`, `malloc_0`, `mkdtemp_failure`, `mkstemp_failure`, `putenv_doublefree`, `random`, `setjmp`, `tgmath`, `tls_init`, `tls_local_exec`, `tls_get_new_dtv`, `udiv`, `rlimit_open_files`, `fpclassify_invalid_ld80`, `syscall_sign_extend`。

以上分类从失败名称归纳，类别存在交叉，且不替代完整日志；同类样例在 RV glibc 和 LA musl/glibc 均有出现，适合作为 libc、locale、正则及 pthread 路径的共同排查入口。

**下一步排查：**先选取不同类别的少量样例单独复现，确认 110 个段错误是否共享启动器或 musl 运行环境故障；再按单项运行库行为分类处理，避免把系统性异常误判成 110 个独立内核缺陷。

LA 的 LTP 过滤组只运行到 musl 前段，启动 106 个 case；105 个 case 输出结束状态，其中 97 个状态为 `139`、4 个为 `32`、3 个为 `0`、1 个为 `2`，第 106 个 `cgroup_fj_function.sh` 在超时前没有结束状态。该输出中 `TPASS=0`、`TFAIL=0`、`TBROK=1`、`TCONF=3`；运行期间反复出现 `cut: /proc/1258/stat: No such file or directory`。`cgroup_fj_common.sh` 报 `TBROK`（缺少 `tst_run`）；`ar01` 因缺少 `ar`、`binfmt_misc01/02` 因驱动不可用报告 `TCONF`。`ask_password.sh`、`assign_password.sh`、`binfmt_misc_lib.sh` 虽显示 `FAIL LTP CASE`，退出状态却为 0，因此这些脚本状态行不能当作 LTP 断言统计或通过数。该组大量 `139` 横跨多类 case，当前输出不足以据此归因到单一 syscall 模块。

**下一步排查：**先检查 `ltp_testcode.sh` 对 `/proc/<pid>/stat` 的读取及 case 启动/回收流程；修复脚本状态采集问题后再分组复测，避免将 `139` 汇总直接归因到各 syscall。对 `ar`、binfmt_misc 和 `tst_run` 分别确认镜像工具、内核配置与脚本版本。
