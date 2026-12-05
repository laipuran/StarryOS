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
| `basic_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] musl/glibc 均启动 32 个用例并输出组结束标记 | LA 两组 `mount` 都返回 `-19`，因此 `umount` 未获验证；有 robust-list `BadAddress` 日志。 |
| `busybox_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] musl/glibc 都结束，各有 55 条 `success` | RV glibc 有 robust-list `BadAddress` 日志但无对应 `FAIL`。 |
| `cyclictest_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] glibc 四项通过；musl 四项因测试盘调度接口失败 | 两组都正常结束并停止了 hackbench；musl 失败原因见下文。 |
| `iozone_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 两种 libc 的缩小规模写读检查均完成并输出数据 | LA 未复测赛题四进程配置，不推断完整吞吐结果。 |
| `iperf_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] musl 复测六项通过；glibc 历史六项通过 | 本轮未重跑 glibc。 |
| `libcbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `libctest_testcode.sh` | [x] musl 未见 `FAIL`；glibc 有 45 条失败、24 个不同样例 | [x] musl 217 项通过；glibc 143 项已启动、30 次失败，整组超时 | glibc 的 Locale/宽字符、stdio、正则、pthread 等问题仍存在，见下文。 |
| `lmbench_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 两种 libc 的 `lat_syscall` 默认自动标定在缩小规模检查中超时 | 显式固定标定参数时能输出 `null` 和 `read` 测量；原组未验证。 |
| `ltp_testcode.sh` | [x] 部分运行至 `cgroup_fj_proc` 后达到 30 分钟上限 | [x] 两种 libc 的 `open10` 通过；`access01`、`fs_bind08.sh` 已到达实际断言 | RV 有 `TFAIL` 65、`TBROK` 24、`TCONF` 61；两架构仍仅有部分覆盖。 |
| `lua_testcode.sh` | [x] musl/glibc 均结束，日志未见 `FAIL` 标记 | [x] 过滤器 rc=0 | 未记录具体失败样例；rc=0 不等于每个断言通过。 |
| `netperf_testcode.sh` | [x] musl/glibc 的测试段均报告 success | [x] glibc 五项通过；musl 四项通过，`TCP_CRR` 超时 | `enable_enobufs` 在 RV 及 LA 日志中仍有 errno 92 提示；不能据此判定 `TCP_CRR` 的根因。 |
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
- LA `lmbench`：两个 libc 的 `lat_syscall -N 1 -P 1` 在 8 秒缩小规模检查中未结束。显式给定 `ENOUGH=10000 TIMING_O=0 LOOP_O=0` 时两者的 `null` 和 `read` 都能输出测量；下一步定位默认标定耗时并复测完整脚本，不用固定参数结果代替原始测试。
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

- **测试盘：**musl `cyclictest` 报 `unable to get scheduler parameters`。盘内 `libc.so` 的 `sched_getscheduler`、`sched_getparam`、`sched_setscheduler` 直接返回 `ENOSYS`；串口 syscall 跟踪未出现这三个调用。下一步用修正该接口的测试盘复测，不用内核绕过用户态报错。
- **glibc `libctest`：**定向运行 55 秒，启动 143 项、完成 142 项，其中 112 条 `Pass!`、30 条 `FAIL`；动态 `string_memmem` 未结束。Locale 和宽字符（`clocale_mbfuncs`、`mbc`、`fgetwc_buffering`），stdio 和转换（`fscanf`、`fwscanf`、`setvbuf_unget`），正则（`fnmatch`、`regex_ere_backref`、`regex_escaped_high_byte`），线程同步（`pthread_cancel*`、`pthread_robust_detach`、`pthread_condattr_setclock`、`sem_init`），以及 `daemon_failure` 和 `dn_expand_*` 仍需分别核查；与 RV glibc 同类问题一起验证。musl `pthread_robust_detach` 静态、动态变体都报告 `Pass!`，但内核仍有 robust-list `BadAddress` 日志。
- **挂载与权限：**`basic` 的 `test_mount` 返回 `-19`，`test_umount` 挂载前置步骤失败。LTP `fs_bind08.sh` 在两种 libc 均进入并完成断言（3 通过、26 失败），失败集中在 bind mount、传播与卸载；musl `access01` 记录 150 通过、49 失败。下一步复测公共 VFS 的 VFAT、绑定挂载/传播和权限检查，不把这些结果记为架构启动失败。
- **LTP 覆盖：**两种 libc 的 `open10` 均有 9 个通过断言；全量 LTP 未重跑。历史上 `cgroup_fj_common.sh` 缺少 `tst_run`，`ar01` 缺少 `ar`，`binfmt_misc01/02` 缺少相应驱动，仍需分开核实。LTP 判定以 `TPASS`/`TFAIL` 等断言为准，不以分片进程退出码代替。
- **netperf musl：**原脚本的 `TCP_CRR` 未在 55 秒内报告结束；同组四项及 glibc 全组均成功。`TCP_CRR` 单独运行（定时 1 秒、定量 10 次）均成功；另在诊断脚本中让 netserver 先启动，再运行原顺序的五项，两轮均结束。尚未验证原脚本的超时根因，不把这两轮计为原脚本通过。
