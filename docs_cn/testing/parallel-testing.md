# 定向测试与分片并行

已知失败样例时，先在单个客体里复现。要在公开盘上搜索更多受影响用例时，按架构构建后分给多个 QEMU 实例执行。竞赛内核仍在一个客体中串行运行各测试点。

```mermaid
flowchart TD
    A["宿主机：xtest scan"] --> B["按架构构建 ELF"]
    B --> C["快照 1：musl 批次"]
    B --> D["快照 2：glibc 批次"]
    C --> E["results.csv 和分片日志"]
    D --> E
    E --> F["复核未启动位置"]
    F --> G["resume：写入新目录"]
```

先按[测试盘与执行入口](execution.md#测试盘与执行入口)准备镜像。下文 `just test` 在开发容器内执行；`xtest` 和 `just test-shards` 在[宿主机](../tools/xtest/README.md)执行。

## 定向与分片回归

给 `just test` 传入一个或多个过滤器，可定向或批量回归。每个过滤器会单独构建并启动 QEMU：

```sh
just test rv ltp:open10
just test rv ltp:open10 ltp:openat01 basic_testcode.sh
just test la ltp:musl:open10 ltp:glibc:open10
```

RV 定向运行 `basic_testcode.sh` 时，启动脚本会把 VFAT 检查加入公开测试盘的临时副本，并额外挂载临时 VFAT 盘；原测试盘保持不变。该检查只用于此定向回归，不属于评测 ELF 的启动脚本；本地运行需要 `debugfs`（Dev Container 已提供）。

管道原子性和 Unix abstract bind 诊断使用宿主 `xtest probe`：内置 `.c` 源码在容器内静态交叉编译后放入私有 replay 辅助盘，源码归档为证据目录中的 `probe.c`，客体原始输出在 `<arch>.log`，过程日志为证据目录中的 `process.log`。默认非 JSON 输出按架构/libc 打印目标类型、通过/失败、断言摘要、失败原因/编译错误与 `证据目录：`；`--quiet` 抑制进度/心跳，`--verbose` 把原始过程输出写到 stderr。内置探针在普通和 `--json` 模式下都严格校验：manifest 的 arch/libc 匹配、`mode=guest`、`launch_check=passed`、`SNAPSHOT=y`、QEMU 参数含 `-snapshot`、`artifact_conflicts=[]`、`source_conflict` 不为真；summary 的 `complete=true`、`host_exit=0`、`errors=[]`、`guest_status=[0]`；以及日志中的专用断言标记和最终通过标记。`--libc both`（或 `all`）分别为 musl、glibc 启动独立 VM 并保留两份证据。

```sh
export PATH=/usr/bin:/bin:$PATH MSYS_NO_PATHCONV=1
xtest=tools/xtest/target/debug/xtest
"$xtest" probe rv tests/probes/pipe-atomicity.c --libc musl
"$xtest" probe la tests/probes/pipe-atomicity.c --libc musl
"$xtest" probe rv tests/probes/unix_abstract_bind_regression.c --libc both
"$xtest" probe la tests/probes/unix_abstract_bind_regression.c --libc both
```

管道探针直接调用 `pipe2`、`write`、`read` 和 `fcntl`，检查并发阻塞短记录、非阻塞空间不足时的 `EAGAIN` 且无部分数据、空间足够时的完整写入、大于 `PIPE_BUF` 时合法的 `EAGAIN` 或经字节核验的短写、读端关闭时的 `EPIPE`，以及一线程阻塞写期间另一线程用 `F_SETPIPE_SZ` 扩容后的恢复写入；还验证占用超出时缩容 `EBUSY`、排空后缩容成功。双写者 barrier 只保证到达启动点，`sched_yield`/`FIONREAD` 记录可见状态但不能证明 writer 已进入内核阻塞态，故不将该 case 当作确定的旧版区分器；稳定红色反馈由非阻塞断言提供。扩容用例也不声称直接观察到 wait-queue 注册。Unix abstract bind 探针保留流/数据报最终引用、并发布局、SCM_RIGHTS 压力、`CLONE_FILES` 和 `pidfd_getfd` 等原断言，压力项仍标明精确关闭交错未证明。

`xtest probe` 按仓库内的相对源码路径识别上述两个内置探针，内置探针不能与 `--guest` 同用且要求 `SNAPSHOT=y`。管道默认 musl、未显式设置 `SMP` 时使用 `SMP=2`、默认编译参数 `-std=gnu11 -O2 -static -pthread`，核对六项结果及最终通过标记。Unix 默认两套 libc、`SMP=1`、默认编译参数 `-std=c11 -static -O2 -Wall -Wextra -Werror -pthread`，要求每个目标的日志都有最终通过标记；Unix 内置探针拒绝 `CI_TEST=y` 或非空 `EXTRA_DISK`，要求使用私有 replay 盘和客体状态。任一日志含失败标记、缺少断言或客体状态异常都会使命令失败。每架构的外层时限默认 180 秒，分别由 `PIPE_TEST_TIMEOUT` 和 `UNIX_ABSTRACT_BIND_TIMEOUT` 指定。`--cflag` 可重复以替换默认编译参数，`--input <相对路径>` 可重复以纳入未跟踪源码，`--patch` 可重复。其他 `.c` 源为自定义探针，`--guest` 或非 `.c` 源作为客体 shell 脚本；普通模式下它们沿用编译/客体退出状态判定，`--json` 模式还严格校验 manifest、summary、非 guest 的 `compile.json` 与原始日志，缺失证据、编译失败或客体非零都会输出结构化错误并退出非零。自定义断言须核对原始输出。

## 分片调度与恢复

需要并行运行时，使用宿主 `xtest scan/resume`；`just test-shards` 直接调用同一宿主调度。分片从测试镜像读取脚本和 LTP 普通文件清单，每个架构只构建一次，再由多个带 `-snapshot` 的 QEMU 实例复用该内核。每个实例只运行一个 libc 的脚本，或同一 libc 下的一批 LTP 文件；批内 LTP 文件按测试脚本顺序执行，批间并行。LA 实例使用不同的宿主机转发端口。默认并发数为 8、每批 32 个 LTP 文件；`just test-shards` 可传入架构、并发数和可选分片选择器：

```sh
just test-shards all 8
just test-shards rv 4 musl:basic_testcode.sh ltp:musl:open10
just test-shards la 2 ltp-batch:musl:open10,openat01
```

分片结果、串口日志和资源摘要默认保存在 `/tmp/opencode/starryos-shards/`。可通过 `--results-dir`（优先于 `TEST_RESULTS_DIR`）指定其他宿主机目录；`--timeout`/`--ltp-timeout` 分别覆盖 `TEST_TIMEOUT`/`TEST_LTP_TIMEOUT` 的普通脚本与 LTP 批次时限；`TEST_BATCH_SIZE` 调整 LTP 批大小，`TEST_MIN_MEM_GIB` 调整宿主可用内存硬下限。默认值分别为每批 32 个 LTP 文件、LTP 批次 5 分钟、普通脚本 30 分钟和 2 GiB。分片时限从容器内实际启动 `run-contest.sh` 前开始计时，不包含容器启动开销。自动、显式和恢复批次还受完整 `starryos.test=` 参数 511 字节限制。`results.csv` 追加 `recovery_of`、`ltp_outcomes`、`ltp_errors`，缺项或标记异常记为 `ltp_mismatch`。

并发参数是活动 VM 上限；调度器按每台 VM 的 `MEM` 配置预留内存，并在硬下限之外只启动当前内存允许的任务，内存回升后继续补充。若实际负载仍使可用内存跌破硬下限，调度器会终止活动任务并记录未运行项。若批次已经输出 `RUN LTP CASE`，调度器会将尚未启动的后缀拆成单项继续排队；已启动但未结束的用例保留在原日志中。若一个用例也未启动，不在同一次运行自动重试，保留原日志以便排查及显式恢复。资源保护或手动中断后，可用原结果文件恢复未完成任务：

```sh
TEST_RESUME_FROM=/tmp/opencode/starryos-shards/<run-id>/results.csv just test-shards all 8
```

恢复时已结束的普通脚本分片不重跑；资源保护、中断及未运行的分片会重新排队，普通脚本超时仍保留为超时结果。LTP 只恢复尚未启动的 case，未开始的批次仍按原批大小运行。恢复结果写入新的运行目录，原日志和清单保留。选择器 `ltp:musl:open10` 仍可单独运行一个 LTP 文件。分片进程退出状态不代表内部断言全部通过，需结合日志中的测试输出判读。

## 计时隔离与性能回归

不同 worktree 共享宿主资源。功能验证在端口隔离、内存充足时可并行。复现 Runner 超时、停组或时间阈值失败时，优先独占逻辑核，避开同一物理核的 SMT 争用；无法隔离时，将重负载 QEMU 任务串行安排，记录宿主负载和并发情况。`contest compare` 的独占租约只协调使用同一资源目录的任务。

性能回归使用相同测试盘、虚拟机配置、宿主负载和用例顺序，多轮对比基线与候选。报告指标单位、中位数、范围及异常轮次，注明可能影响结论的调度干扰。

分片复测可用 `TEST_CPU_AFFINITY` 将分片运行器和 QEMU 绑到容器允许的单个逻辑 CPU。该选项仅适用于 `scan`/`resume`，要求并发数为 1，默认不绑核，也不改变虚拟机的 `SMP`、内核的 tick 或测试阈值。

```sh
TEST_CPU_AFFINITY=0 just test-shards la 1 ltp:clock_nanosleep02 ltp:nanosleep01
```

本地运行和测试默认添加 `-snapshot` 保护测试盘，退出后丢弃写入。只有明确需要保留交互操作或测试产生的磁盘修改时才设置 `SNAPSHOT=n`，例如 `SNAPSHOT=n just run rv`。公开的 `pre-20250615` 测试盘用于本地回归，不等同于线上评测镜像；测试进度和输出以 QEMU 串口为准，平台评分以线上结果为准。
