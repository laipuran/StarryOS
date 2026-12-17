# 测试与评测

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [2026 中西部与华南区域赛初赛评测结果](contest-results.md)：内核实现赛道的评分汇总与全部样例结果。
- [本地测试逐项结果](local-test-results.md)：基于公开测试盘的 RISC-V 与 LoongArch 本地用例状态。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。
- [回归故障定位](#回归故障定位)：从启动参数、Runner 标记和首个异常定位内核代码。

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
| 宿主机 `just test-full rv` 或 `just test-full la` | 调用固定容器内的无过滤 `sh scripts/test.sh`，自动检查 [Runner](ltp-runner-design.md) 执行完整性 |
| 容器内无过滤 `just test rv` 或 `just test la` | 运行完整默认调度，手工核对串口与产物 |
| `just test` 的 `ltp:` 过滤和 `just test-shards` 的 LTP 分片（含 `ltp-batch:`） | 直接运行选中程序，绕过默认 Runner 的限时和清组流程 |

`just test-full` 每次验证一个架构，使用公开盘快照。`FULL_TIMEOUT` 为默认流程包含构建在内的整轮秒数（默认 86400），可用 `MEM`、`SMP` 指定资源。LA 自动选择空闲转发端口，也可指定 `HOSTFWD_PORT`。运行前确认固定镜像和测试盘已就绪。程序打印[证据目录](#回归证据与交接)，`inputs.json` 列出未跟踪文件；用 `--input <相对路径>` 逐个将未跟踪的构建输入加入 `combined.patch`。

宿主机自动化直接调用 `python3 -B scripts/regression.py`，参数与 `just test-full` 相同：

```sh
just test-full rv --runner musl getpid01 fork01
just test-full la --guest glibc /path/to/probe.sh
just test-full rv --patch /path/to/first.patch --patch /path/to/second.patch
```

`--runner` 在同一客体里按指定顺序为每项创建独立临时目录，链接原盘文件，逐项启动真实 Runner。`--guest` 将脚本放入私有辅助盘副本，客体在选定 libc 目录运行 `/bin/sh`，`$1` 是该目录的绝对路径，脚本应返回 0。两者都在准备好辅助盘后开始计时。`summary.json` 的 `mode` 区分 `runner`、`guest` 和默认的 `full`；定向结果只用于工单验证。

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

管道原子性定向回归直接调用 `pipe2`、`write`、`read` 和 `fcntl`，检查并发阻塞短记录、非阻塞空间不足时的 `EAGAIN` 且无部分数据、空间足够时的完整写入、大于 `PIPE_BUF` 时合法的 `EAGAIN` 或经字节核验的短写、读端关闭时的 `EPIPE`，以及一线程阻塞写期间另一线程用 `F_SETPIPE_SZ` 扩容后的恢复写入；还验证占用超出时缩容 `EBUSY`、排空后缩容成功。双写者 barrier 只保证到达启动点，`sched_yield`/`FIONREAD` 记录可见状态但不能证明 writer 已进入内核阻塞态，故不将该 case 当作确定的旧版区分器；稳定红色反馈由非阻塞断言提供。扩容用例也不声称直接观察到 wait-queue 注册。脚本要求快照运行：

```sh
export PATH=/usr/bin:/bin:$PATH MSYS_NO_PATHCONV=1
just container env MEM=1G SMP=2 SNAPSHOT=y bash scripts/test-pipe-atomicity.sh rv
just container env HOSTFWD_PORT=15542 MEM=1G SMP=2 SNAPSHOT=y bash scripts/test-pipe-atomicity.sh la
```

测试使用公开盘临时副本；QEMU 直接加载修正加载地址后的 ELF。脚本验证 ELF、无裸内核 `.bin`、`PIPE_ATOMICITY_GUEST_STATUS=0`、`-snapshot`，并按 `run-contest.sh` 的 `printf %q` 规则匹配内核路径。


需要并行运行时，使用 `just test-shards`。该命令从测试镜像读取脚本和 LTP 普通文件清单，每个架构只构建一次，再由多个带 `-snapshot` 的 QEMU 实例复用该内核。每个实例只运行一个 libc 的脚本，或同一 libc 下的一批 LTP 文件；批内 LTP 文件按测试脚本顺序执行，批间并行。LA 实例使用不同的宿主机转发端口。默认并发数为 8、每批 32 个 LTP 文件，可传入架构、并发数和可选分片选择器：

```sh
just test-shards all 8
just test-shards rv 4 musl:basic_testcode.sh ltp:musl:open10
just test-shards la 2 ltp-batch:musl:open10,openat01
```

分片结果、串口日志和资源摘要默认保存在 `/tmp/opencode/starryos-shards/`。可通过 `TEST_RESULTS_DIR` 指定其他宿主机目录；`TEST_BATCH_SIZE` 调整 LTP 批大小，`TEST_LTP_TIMEOUT` 和 `TEST_TIMEOUT` 分别调整 LTP 批次和普通脚本的时限，`TEST_MIN_MEM_GIB` 调整宿主可用内存硬下限。默认值分别为每批 32 个 LTP 文件、LTP 批次 5 分钟、普通脚本 30 分钟和 2 GiB。并发参数是活动 VM 上限；调度器按每台 VM 的 `MEM` 配置预留内存，并在硬下限之外只启动当前内存允许的任务，内存回升后继续补充。若实际负载仍使可用内存跌破硬下限，调度器会终止活动任务并记录未运行项。若批次已经输出 `RUN LTP CASE`，调度器会将尚未启动的后缀拆成单项继续排队；已启动但未结束的用例保留在原日志中。若一个用例也未启动，不在同一次运行自动重试，保留原日志以便排查及显式恢复。资源保护或手动中断后，可用原结果文件恢复未完成任务：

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
