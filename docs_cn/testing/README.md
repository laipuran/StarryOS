# 测试与评测

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [2026 中西部与华南区域赛初赛评测结果](contest-results.md)：内核实现赛道的评分汇总与全部样例结果。
- [本地测试逐项结果](local-test-results.md)：基于公开测试盘的 RISC-V 与 LoongArch 本地用例状态。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。
- [回归故障定位](#回归故障定位)：从启动参数、Runner 标记和首个异常定位内核代码。
- [xtest 工作流规格](xtest.md)：任务隔离、证据判定、历史查询与竞赛清单准入。

## 宿主机 xtest

在仓库根目录构建独立的 Linux 宿主工具。宿主需具备 stable Rust、C 编译器和 `tools/xtest/Cargo.lock` 对应的 Cargo 缓存。SQLite 随宿主依赖构建。执行回归另需固定开发镜像和对应架构的公开盘。

```sh
cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline
xtest=tools/xtest/target/debug/xtest
"$xtest" run all --libc both timerfd_create01 timerfd02
"$xtest" scan la -j 2 ltp-batch:musl:open10,openat01
"$xtest" probe rv tests/probes/pipe-atomicity.c
```

Just 提供同一工具的日常入口，按需触发离线构建；参数原样传给 `xtest`：

```sh
just xtest run all --libc both timerfd_create01 timerfd02
just xtest probe rv tests/probes/pipe-atomicity.c
just xtest contest plan --rev HEAD --case timerfd02
```

在本轮结束前保持源码不变。同一工作树的独立构建或回归会被拒绝；并行开发使用不同 worktree。`run` 每个组合按请求顺序启动一次客体，`full` 走无过滤流程，前一轮执行失败时停止。`scan` 在一轮任务内复用内核并行分片，`resume <原 results.csv>` 只恢复未启动项。自定义结果根目录时两次传相同 `--results-dir`。以上命令均使用快照；用可重复的 `--input <相对路径>` 纳入未跟踪输入。`probe` 的 `.c` 文件在容器内静态交叉编译，其他文件作为 shell 脚本运行。自定义断言须核对原始输出。

`scan` 和 `resume` 由宿主 Rust 调度器制定请求计划，容器内复用原有清单读取、内核构建和产物校验。不同工作树的实例在 `/tmp/opencode/starryos-xtest-resources` 协调 VM 内存、任务名额和 LA 转发端口，退出或异常终止后由文件锁释放租约；使用 `TEST_CPU_AFFINITY` 的时序实验与普通 VM 互斥。恢复保留原结果目录的全部日志和清单，只把未启动后缀写入新运行目录；普通脚本按原完成状态续排，LTP 已启动未完成项留在原尝试，缺原件或清单冲突时拒绝恢复。结果目录中的 `manifest.json` 记录源码、容器、构建摘要和请求清单，`results.csv` 记录每个分片的覆盖与恢复来源。宿主入口统一为 `xtest` 或 `just xtest`：`just test-full` 直接调用 `xtest full`，`just test-shards` 直接调用 `xtest scan/resume`，任务锁由 Rust 与最小 `scripts/task-lock.sh` 共同维护；旧 `regression.py`、`test-shards.sh` 和探针包装脚本已移除。`scripts/` 中剩余的 Python/Shell 只承担容器、镜像、QEMU、构建及容器内低层准备。

`scan` 和 `resume` 要求 `SNAPSHOT=y`。恢复时保留原目录中的 `manifest.json`、`results.csv` 和分片日志。工具按 `requests` 逐位置核对所选架构的记录，缺行视为状态未知并停止恢复。缺少请求计划或 `recovery_of` 列的旧证据可用 `import` 查询历史。

`run` 和 `full` 启动客体前把执行计划写到 `Campaign:` 目录。用 `"$xtest" campaign <目录>` 从原件重建请求顺序、首次结果和后续尝试。保留整个目录，重复文件名按原始序号区分。定向恢复时给原 `run` 命令追加 `--recover <目录>`，保持源码、参数、补丁与文件顺序一致。只派发未启动位置；已启动无状态以及失败项保留在原尝试中。恢复后的子序列只证明该次实际执行的顺序。`full` 的完整负载需重新运行。

用各次 `Evidence:` 打印的目录导入；`import` 返回运行标识。索引按 Git 公共目录区分，默认位于 `${XDG_STATE_HOME:-$HOME/.local/state}/starryos/xtest/`，可用 `--db <路径>` 指定。`status` 和清单查询复核目标树参与判定的原件，`diff` 复核可比较版本的原件。其他版本的 `stale` 引用来自索引，需要核实历史文件时使用 `report` 或 `history`。先将需要长期保留的目录完整归档，相同内容在新路径重导会更新位置。

```sh
"$xtest" import <证据目录>...
"$xtest" report <运行标识>
"$xtest" history timerfd02 --json
"$xtest" status --rev HEAD
"$xtest" diff 5ad66eaa 4c14b46d
"$xtest" contest candidates --rev HEAD --explain
"$xtest" contest plan --rev HEAD --case timerfd02
"$xtest" contest plan --rev HEAD --case timerfd02 --budget budget.json --confirm-budget <sha256>
"$xtest" contest compare <plan-id> --budget budget.json --confirm-budget <sha256> --output <新证据目录>
"$xtest" contest verify <plan-id> --budget budget.json --confirm-budget <sha256> --serial-report <证据目录>/contest-report.json
"$xtest" contest apply <plan-id> --budget budget.json --confirm-budget <sha256> --serial-report <证据目录>/contest-report.json --write
```

`report` 的 `complete` 只表示执行覆盖；`--json` 给出各类断言的原始行号。查询成功可包含失败项。分片与探针分别提供扫描和诊断证据。旧日志缺来源或环境指纹时，`history` 可查观测值，准入仍要求补证。`contest candidates` 默认只显示候选，`--explain` 同时显示阻止原因。

解析规则升级后，旧索引中的 `reimport_required` 表示需要用 `xtest import <原证据目录>` 重新解析。重导相同原件保留运行身份，更新断言归属与证据检查结果。回放目录须保留与采集摘要一致的 `replay.img`。旧日志缺少 Runner 二进制摘要或已复核的源码摘要时，后续用例启动只能证明执行有进展，清组结果仍为 `cleanup_unknown`。修改 `runner/src/main.rs` 后，须复核清组和失败停止行为，再更新 `tools/xtest/src/ltp.rs` 中的源码摘要。

竞赛清单计划绑定基线提交与有效树、`runner/contest.txt` 原始/目标字节摘要和候选、当前固定容器内容 ID、工具链、RV 和 LA 测试盘摘要，以及确认后的预算；任何一项变化都会生成不同的计划标识。`contest plan` 默认只预览 diff；`plan --json` 给出完整绑定和阻止原因。预算文件是严格字段 JSON：

```json
{
  "version": 1,
  "profile": "contest",
  "total_time_limit_s": 3600,
  "ltp_time_limit_s": 1800,
  "safety_margin_s": 60,
  "approved_by": "reviewer"
}
```

`--confirm-budget` 必须是预算原始文件字节 SHA-256 的 64 位小写十六进制值；缺少确认、摘要不匹配或字段非法时预算标为不可信。未知或未确认预算仍可执行实测，但 `confirmed_budget_margin` 不通过并阻止 `verify` 与写入。余量要求每次基线/目标运行的实测总时间与 LTP 时间都不超过对应上限减去安全余量。

`contest compare` 要求当前工作树干净、HEAD 与计划提交一致且原始清单字节未变。它按 RV 基线、RV 目标、LA 基线、LA 目标串行执行竞赛 profile 对照，每次运行持有跨工作树时序独占租约；目标变体只通过临时补丁替换 `runner/contest.txt`。输出目录保存四轮 Campaign 原件、`manifest.patch` 和 `contest-report.json`。报告逐项给出 `isolated_timing`、`matched_build_inputs`、`snapshot`、`loaded_elf`、`embedded_manifest`、`full_prefix_and_disk_order`、`unique_status`、`strict_additions`、`cleanup`、`existing_coverage_and_assertions`、`following_groups`、`total_and_ltp_time`、`confirmed_budget_margin` 的判定与原始证据位置；新增项须在四组合严格通过，既有项不得退化、丢覆盖或减少断言，lmbench 与 UnixBench 后续组必须按序完成。

`contest verify` 重算计划并复核预算确认和工作树，按报告定位四轮原件，重新执行串行判定。完整通过的串行对照可以补足候选缺测；所选条件下的正反证据冲突和原件冲突仍需人工复核。缺少对照、并发干扰、原件变化或任一检查失败时列出阻止原因并返回 1。`contest apply` 默认只预览，`--write` 在重复全部校验后，以同目录临时文件写入、fsync、原子重命名并同步目录的方式替换 `runner/contest.txt` 为已验证目标字节；计划变更、目标清单或预算变化会使其失效，不执行 Git 操作。

宿主工具测试：`cargo +stable test --manifest-path tools/xtest/Cargo.toml --locked --offline`。`just xtest`、`just test-full` 与 `just test-shards` 直接通过 `cargo +stable run` 调用 `tools/xtest`，不再经过旧的 Python/Shell 宿主机适配包装。

## 回归证据与交接

长时间回归按轮次在宿主机 `/tmp/opencode/<工单或任务>-<运行标识>/` 保存原始证据。定向实验、增加诊断后的复验各用新目录，工单引用目录和关键行。交接时按以下内容核对：

| 内容 | 记录要求 |
|---|---|
| 复现基线 | `manifest.json` 记录 Git 提交、候选、架构、容器镜像、测试盘、内存、CPU 和实际命令。`combined.patch` 保存相对该提交的相关已跟踪差异；另列影响构建的未跟踪输入。 |
| 允许的改动 | 说明工作树、可改文件和必须保持的行为。诊断以应用已批准候选后的代码为比较基线，区分复原候选与新增诊断。 |
| 运行边界 | 指定容器入口、快照、端口、时限、停止条件和重试范围。分别记录构建、启动虚拟机和进入测试的结果。 |
| 完成证据 | `<架构>.log` 保存构建与运行输出，独立构建可用 `build.log`。`<架构>-timeline.log` 记录相对时间和关键事件。`summary.json` 区分宿主退出、执行覆盖和断言结果，注明首次中断点及未验证范围。 |

## 回归故障定位

先在原始日志中找 `Launching:`。核对 QEMU 的 `-kernel` 直接指向本轮 ELF，公开盘使用 `-snapshot`，产物目录没有裸内核 `.bin`。对实际加载的文件执行 `readelf -hlW <ELF>`，比较入口和首个 `LOAD` 的 `PhysAddr`。`make all` 的产物名分别为 `kernel-rv` 和 `kernel-la`。

| 架构 | 入口 | 首个 `LOAD` 物理地址 |
|---|---:|---:|
| RV | `0x80200000` | `0x80200000` |
| LA | `0x200040` | `0x200000` |

进入 LTP 后，按 [Runner](../../runner/src/main.rs) 的输出顺序核对同一 libc、同一用例。`RUN LTP CASE` 表示开始尝试启动；`TIMEOUT LTP CASE` 表示观察到限时；`FAIL LTP CASE <名称> : <状态>` 记录组长的实际退出状态，状态可以为 0。取得状态后仍需确认进程组清理完成。判断断言结果时查看原始 `TPASS`、`TFAIL`、`TBROK` 和跳过记录。

| 首个异常或现象 | 从哪里查 | 需要区分的情况 |
|---|---|---|
| `panicked at` 或创建任务时报 `ENOMEM` | [clone](../../kernel/src/syscall/task/clone.rs) → [new_user_task](../../kernel/src/task/user.rs) → [TaskInner::new](../../vendor/axtask-0.3.0-preview.2/src/task.rs) | 保存首次 panic 的下一行和回溯，按分配点区分任务栈、其他堆分配和[用户缺页](../../kernel/src/mm/aspace/mod.rs)。仅凭 `ENOMEM` 无法确定分配点。 |
| 任务退出后内存仍紧张 | [do_exit](../../kernel/src/task/ops.rs) → [exit_current、poll_gc](../../vendor/axtask-0.3.0-preview.2/src/run_queue.rs) | 分别核对父进程可读取的退出状态、`EXITED_TASKS` 队列长度和 `Arc::try_unwrap` 失败数。任务标为 `Exited` 时，栈可能仍在队列中。 |
| `leader not reaped` 或 `group still present` | [进程组信号投递](../../kernel/src/task/signal.rs) 与 [publish_fork、exit](../../vendor/starry-process-0.2.0/src/process.rs) | 前者检查 `waitpid` 是否取得组长状态；后者对比投递和清组探测时的活跃成员，核对期间新发布的子进程。 |
| tmpfs 写入时内存耗尽 | [MemoryFs](../../kernel/src/pseudofs/tmp.rs) → [CachedFile、PageCache](../../vendor/axfs-ng-0.3.0-preview.2/src/highlevel/file.rs) | 比较文件逻辑长度、实际分配的缓存页和截断或删除后释放的页数。 |
| 系统调用写回用户地址时卡住 | [mincore 写回](../../kernel/src/syscall/mm/mincore.rs) 与[缺页处理](../../kernel/src/mm/aspace/mod.rs) | 检查 `vm_write_slice` 触发缺页时是否需要再次获取调用方持有的地址空间锁。 |

## 测试盘与执行入口

在仓库根目录用 `curl`、`xz` 和 `sha256sum` 准备测试盘：

```sh
sh scripts/fetch-test-images.sh       # 下载两架构；也可显式选 rv 或 la
```

脚本使用赛题链接所指仓库的 [pre-20250615 公开发布](https://github.com/oscomp/testsuits-for-oskernel/releases/tag/pre-20250615)，校验压缩文件后在 `testdata/` 解包。两张盘的逻辑大小各 4 GiB，Git 忽略 `.img` 文件。公开盘适合本地回归；线上评测使用平台自己的镜像。

运行前先准备对应架构的测试盘。`just run` 启动本地竞赛 ELF 并进入 BusyBox 交互 shell；`just test` 直接加载 ELF 执行测试盘中的用例。RV 使用 VirtIO MMIO，LA 使用 VirtIO PCI。`make all` 生成竞赛 ELF 和 Runner 辅助盘（RV `disk.img`、LA `disk-la.img`）：

```sh
just run rv
just run la
just test rv
just test la
```

RV 和 LA 默认串行运行时，先跑完 Lua、netperf 和两套 libc 的 LTP，再运行 lmbench，最后运行 UnixBench，避免 lmbench 自动标定耗尽后续测试时间。若 LTP 监控异常导致停组，lmbench 和 UnixBench 也不会启动。定向过滤和分片不受此顺序影响。`make all` 默认使用[竞赛清单](ltp-runner-design.md#竞赛清单)，`make all LTP_PROFILE=full` 和本地 `just test-full` 使用全量路径。

默认测试从只读辅助盘启动 [Rust Runner](ltp-runner-design.md)，每项限时 30 秒。`TIMEOUT LTP CASE` 记录到期事件；若此时组长已经退出，`exit may have raced` 表示无法判断退出和到期的先后，取得真实退出状态并确认清组后继续。`FAIL LTP CASE` 沿用原脚本的状态格式，内部断言需结合原始输出判读。监控出错、状态或清组无法确认时停止后续测试。

### LTP 验证入口

| 入口 | 验证范围 |
|---|---|
| 宿主机 `just test-full rv` 或 `just test-full la` | 直接调用 `xtest full`，在固定容器执行无过滤流程并检查 [Runner](ltp-runner-design.md) 执行完整性 |
| 容器内无过滤 `just test rv` 或 `just test la` | 运行完整默认调度，手工核对串口与产物 |
| `just test` 的 `ltp:` 过滤和 `just test-shards` 的 LTP 分片（含 `ltp-batch:`） | 直接运行选中程序，绕过默认 Runner 的限时和清组流程 |

`just test-full` 每次验证一个架构，使用公开盘快照。`FULL_TIMEOUT` 为默认流程包含构建在内的整轮秒数（默认 86400），可用 `MEM`、`SMP` 指定资源。LA 自动选择空闲转发端口，也可指定 `HOSTFWD_PORT`。运行前确认固定镜像和测试盘已就绪。程序打印 `Campaign:` 证据目录，`inputs.json` 列出未跟踪文件；用 `--input <相对路径>` 逐个将未跟踪的构建输入加入 `combined.patch`。

宿主机自动化直接使用 `just xtest` 或构建后的 `xtest` 子命令，不再经过旧参数适配脚本：

```sh
just xtest run rv --libc musl getpid01 fork01
just xtest probe la --libc glibc --guest /path/to/probe.sh
just xtest full rv --patch /path/to/first.patch --patch /path/to/second.patch
just test-full rv --patch /path/to/first.patch --patch /path/to/second.patch
```

`run` 在同一客体里按指定顺序为每项创建独立临时目录，链接原盘文件，逐项启动真实 Runner。`probe --guest` 将脚本放入私有辅助盘副本，客体在选定 libc 目录运行 `/bin/sh`，`$1` 是该目录的绝对路径，脚本应返回 0。两者都在准备好辅助盘后开始计时。`summary.json` 的 `mode` 区分 `runner`、`guest` 和默认的 `full`；定向结果只用于工单验证。

`--patch` 在当前仓库旁创建分离工作树，先应用当前差异和指定输入，再依次应用补丁，冲突即停。工作树和证据保留供核对，`inputs.json` 记录补丁顺序、来源和 SHA-256。缺盘时硬链接主工作树的对应盘，要求同一文件系统。组合运行结束后可在该工作树核对 `git diff --binary HEAD` 与 `combined.patch`。

QEMU 启动后，串口首次出现以 `panicked at ` 开头的行时，脚本继续采集 2 秒回溯，再终止本轮命令组并判为未完成。原始日志保留采集期间的全部输出。`summary.json` 的 `first_panic` 记录首次 panic 的原始行号、源码位置和可用的下一行摘要，结合 `last_ltp_case` 定位现场。

单项 LTP 启动后 60 秒宿主时间仍未收到状态时，时间线和 `stalls` 记录提醒。客体时钟可能较慢，提醒不改变 Runner 限时、退出状态或调度顺序。

`summary.json` 的 `complete` 要求宿主成功退出、QEMU 快照直载预期地址的 ELF、产物目录无 `.bin`、两套 libc 的 LTP 按盘上清单逐项启动并取得唯一状态、UnixBench 按脚本输出全部数值，且没有异常停组。缺项、重复、乱序或中断均返回非零。先查 `errors`、`last_group` 和 `last_ltp_case`，再按时间线回看原始日志。`nonzero` 与 `timeouts` 可以重叠；内部断言需另读原始输出，`complete` 不代表全部通过或平台得分。

### 定向与分片回归

给 `just test` 传入一个或多个过滤器，可定向或批量回归。每个过滤器会单独构建并启动 QEMU：

```sh
just test rv ltp:open10
just test rv ltp:open10 ltp:openat01 basic_testcode.sh
just test la ltp:musl:open10 ltp:glibc:open10
```

RV 定向运行 `basic_testcode.sh` 时，启动脚本会把 VFAT 检查加入公开测试盘的临时副本，并额外挂载临时 VFAT 盘；原测试盘保持不变。该检查只用于此定向回归，不属于评测 ELF 的启动脚本；本地运行需要 `debugfs`（Dev Container 已提供）。

管道原子性和 Unix abstract bind 诊断使用宿主 `xtest probe`：C 源码在容器内静态交叉编译后放入私有 replay 辅助盘，源码归档为证据目录中的 `probe.c`，客体原始输出在 `<arch>.log`。证据摘要校验快照、ELF 直载、`guest_status=[0]`、完整执行及无产物冲突；`--libc both`（或 `all`）分别为 musl、glibc 启动独立 VM 并保留两份证据。

```sh
export PATH=/usr/bin:/bin:$PATH MSYS_NO_PATHCONV=1
xtest=tools/xtest/target/debug/xtest
"$xtest" probe rv tests/probes/pipe-atomicity.c --libc musl
"$xtest" probe la tests/probes/pipe-atomicity.c --libc musl
"$xtest" probe rv tests/probes/unix_abstract_bind_regression.c --libc both
"$xtest" probe la tests/probes/unix_abstract_bind_regression.c --libc both
```

管道探针直接调用 `pipe2`、`write`、`read` 和 `fcntl`，检查并发阻塞短记录、非阻塞空间不足时的 `EAGAIN` 且无部分数据、空间足够时的完整写入、大于 `PIPE_BUF` 时合法的 `EAGAIN` 或经字节核验的短写、读端关闭时的 `EPIPE`，以及一线程阻塞写期间另一线程用 `F_SETPIPE_SZ` 扩容后的恢复写入；还验证占用超出时缩容 `EBUSY`、排空后缩容成功。双写者 barrier 只保证到达启动点，`sched_yield`/`FIONREAD` 记录可见状态但不能证明 writer 已进入内核阻塞态，故不将该 case 当作确定的旧版区分器；稳定红色反馈由非阻塞断言提供。扩容用例也不声称直接观察到 wait-queue 注册。Unix abstract bind 探针保留流/数据报最终引用、并发布局、SCM_RIGHTS 压力、`CLONE_FILES` 和 `pidfd_getfd` 等原断言，压力项仍标明精确关闭交错未证明。

`xtest probe` 按仓库内的源码路径识别上述两个内置探针。管道默认 musl、`SMP=2`、`-std=gnu11 -O2 -static -pthread`，核对六项结果及最终通过标记。Unix 默认 `SMP=1`、`-std=c11 -static -O2 -Wall -Wextra -Werror -pthread`，要求两套 libc 均有最终通过标记。任一日志含失败标记、缺少断言或客体状态异常都会使命令失败。每架构的外层时限默认 180 秒，分别由 `PIPE_TEST_TIMEOUT` 和 `UNIX_ABSTRACT_BIND_TIMEOUT` 指定。`--cflag` 可重复以替换默认编译参数，`--input <相对路径>` 可重复以纳入未跟踪源码。

需要并行运行时，使用宿主 `xtest scan/resume`；`just test-shards` 直接调用同一宿主调度。分片从测试镜像读取脚本和 LTP 普通文件清单，每个架构只构建一次，再由多个带 `-snapshot` 的 QEMU 实例复用该内核。每个实例只运行一个 libc 的脚本，或同一 libc 下的一批 LTP 文件；批内 LTP 文件按测试脚本顺序执行，批间并行。LA 实例使用不同的宿主机转发端口。默认并发数为 8、每批 32 个 LTP 文件；`just test-shards` 可传入架构、并发数和可选分片选择器：

```sh
just test-shards all 8
just test-shards rv 4 musl:basic_testcode.sh ltp:musl:open10
just test-shards la 2 ltp-batch:musl:open10,openat01
```

分片结果、串口日志和资源摘要默认保存在 `/tmp/opencode/starryos-shards/`。可通过 `TEST_RESULTS_DIR` 指定其他宿主机目录；`TEST_BATCH_SIZE` 调整 LTP 批大小，`TEST_LTP_TIMEOUT` 和 `TEST_TIMEOUT` 分别调整 LTP 批次和普通脚本的时限，`TEST_MIN_MEM_GIB` 调整宿主可用内存硬下限。默认值分别为每批 32 个 LTP 文件、LTP 批次 5 分钟、普通脚本 30 分钟和 2 GiB。分片时限从容器内实际启动 `run-contest.sh` 前开始计时，不包含容器启动开销。自动、显式和恢复批次还受完整 `starryos.test=` 参数 511 字节限制。`results.csv` 追加 `recovery_of`、`ltp_outcomes`、`ltp_errors`，缺项或标记异常记为 `ltp_mismatch`。

并发参数是活动 VM 上限；调度器按每台 VM 的 `MEM` 配置预留内存，并在硬下限之外只启动当前内存允许的任务，内存回升后继续补充。若实际负载仍使可用内存跌破硬下限，调度器会终止活动任务并记录未运行项。若批次已经输出 `RUN LTP CASE`，调度器会将尚未启动的后缀拆成单项继续排队；已启动但未结束的用例保留在原日志中。若一个用例也未启动，不在同一次运行自动重试，保留原日志以便排查及显式恢复。资源保护或手动中断后，可用原结果文件恢复未完成任务：

```sh
TEST_RESUME_FROM=/tmp/opencode/starryos-shards/<run-id>/results.csv just test-shards all 8
```

恢复时已结束的普通脚本分片不重跑；资源保护、中断及未运行的分片会重新排队，普通脚本超时仍保留为超时结果。LTP 只恢复尚未启动的 case，未开始的批次仍按原批大小运行。恢复结果写入新的运行目录，原日志和清单保留。选择器 `ltp:musl:open10` 仍可单独运行一个 LTP 文件。分片进程退出状态不代表内部断言全部通过，需结合日志中的测试输出判读。

复测对宿主调度敏感的时间阈值时，可用 `TEST_CPU_AFFINITY` 将分片运行器和 QEMU 绑到容器允许的单个逻辑 CPU。该选项要求并发数为 1，默认不绑核，也不改变虚拟机的 `SMP`、内核的 tick 或测试阈值。

```sh
TEST_CPU_AFFINITY=0 just test-shards la 1 ltp:clock_nanosleep02 ltp:nanosleep01
```

本地运行和测试默认添加 `-snapshot` 保护测试盘，退出后丢弃写入。只有明确需要保留交互操作或测试产生的磁盘修改时才设置 `SNAPSHOT=n`，例如 `SNAPSHOT=n just run rv`。公开的 `pre-20250615` 测试盘用于本地回归，不等同于线上评测镜像；测试进度和输出以 QEMU 串口为准，平台评分以线上结果为准。

## LA glibc 测试盘补充依赖

公开 LA 测试盘缺少 glibc 的 C.UTF-8 locale 和动态线程取消需要的 `libgcc_s.so.1`。需要复测相关用例时，单独生成本地镜像：

```sh
just container bash scripts/prepare-la-glibc-image.sh testdata/sdcard-la.img testdata/sdcard-la-glibc-local.img
just container make test-la TEST_IMAGE_LA=testdata/sdcard-la-glibc-local.img TEST_ONLY=glibc:libctest_testcode.sh SNAPSHOT=y
```

脚本不覆盖已有目标，不修改公开盘、公开测试程序或平台镜像。使用补充依赖的结果应与公开盘基线分开记录。

## LA lmbench 局部诊断

排查 LA lmbench 标定时，可在 `just run la` 的 BusyBox shell 用原二进制做缩小规模的对照：

```sh
cd /musl
ENOUGH=10000 ./lmbench_all lat_syscall -W 0 -N 1 -P 1 null
```

这是显式跳过自动标定的诊断运行，不替代公开盘原脚本或平台的计时结果。
