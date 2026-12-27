# 测试与评测

先根据要回答的问题选择入口。宿主机命令从仓库根目录运行；容器内命令先按[开发环境](../development/workflow.md#开发环境)准备工具链。

| 要回答的问题 | 执行入口 | 结论边界 |
| --- | --- | --- |
| 程序能在内核上启动吗？ | 容器内 `just test rv ltp:musl:open10` | 查看串口和退出状态，手工核对断言。 |
| 修复能通过四种组合吗？ | 宿主机 `just xtest run all --libc both ppoll01` | 按组合核对指定用例；保留运行 ID。 |
| 哪些用例值得进一步排查？ | 宿主机 `just test-shards all 8` | [本地并行扫描](parallel-testing.md)；用串行复测核查顺序和时序问题。 |
| 怎样检查标准用例没覆盖的语义？ | 宿主机 `just xtest probe rv tests/probes/pipe-atomicity.c` | [探针案例](../development/verification.md#复核管道短写)只覆盖明确检查的行为。 |
| 无过滤流程能否执行完整？ | 宿主机 `just test-full la` | 分开检查覆盖、实际断言、启动与清理；竞赛清单另行验证。 |

## 赛题与评测记录

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [2026 中西部与华南区域赛初赛评测结果](contest-results.md)：内核实现赛道的评分汇总与全部样例结果。
- [竞赛评分与性能分析](contest-analysis.md)：评分模型、双架构时间预算与优化收益。
- [本地测试逐项结果](local-test-results.md)：基于公开测试盘的 RISC-V 与 LoongArch 本地用例状态。
- [GitHub Issues](https://github.com/laipuran/StarryOS/issues)：测试问题、复现证据和验收进度。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。
- [回归故障定位](#回归故障定位)：从启动参数、Runner 标记和首个异常定位内核代码。
- [xtest 工作流规格](xtest.md)：任务隔离、证据判定、历史查询与竞赛清单准入。

## 宿主机 xtest

[构建与首次运行](xtest-guide.md) · [命令与参数](xtest-guide.md#命令与参数) · [JSON 输出](xtest-guide.md#json-输出) · [索引、历史与清单计划](xtest-guide.md#索引与历史查询) · [分片、恢复与性能隔离](parallel-testing.md)

宿主机调度和客体执行分开维护。[xtest 工作流规格](xtest.md)描述工具的设计约束，[LTP Runner](ltp-runner-design.md)说明默认串行路径的计时与清理。复现一次失败时先记录输入，随后按下表交接原件。

## 回归证据与交接

长时间回归按轮次在宿主机 `/tmp/opencode/<工单或任务>-<运行标识>/` 保存原始证据。定向实验、增加诊断后的复验各用新目录，工单引用目录和关键行。交接时按以下内容核对：

| 内容 | 记录要求 |
|---|---|
| 复现基线 | `manifest.json` 记录 Git 提交、候选、架构、容器镜像、测试盘、内存、CPU 和实际命令。`combined.patch` 保存相对该提交的相关已跟踪差异；另列影响构建的未跟踪输入。 |
| 允许的改动 | 说明工作树、可改文件和必须保持的行为。诊断以应用已批准候选后的代码为比较基线，区分复原候选与新增诊断。 |
| 运行边界 | 指定容器入口、快照、端口、时限、停止条件和重试范围。分别记录构建、启动虚拟机和进入测试的结果。 |
| 完成证据 | `<架构>.log` 保存构建与运行输出，独立构建可用 `build.log`。`<架构>-timeline.log` 记录相对时间和关键事件。`summary.json` 区分宿主退出、执行覆盖和断言结果，注明首次中断点及未验证范围。 |

### 复杂任务交接

涉及并发、资源生命周期或跨子系统改动时，重点审查竞态、失败回滚和调用方依赖的行为。在授权范围内，只要能缩小根因范围、排除假设或改善断言，就继续验证下一步。多轮尝试没有新增证据，或确认必须整体重构且无法独立交付时，由任务负责人复核阻塞原因，先考虑调整方案，再决定是否移交。环境或权限缺失单独报告。

可独立验收的部分继续交付。确认移交后，仅将受阻部分写到宿主机 `~/Downloads/StarryOS-issue-<编号>-<短提交>-<时间戳>.md`，使用新文件保留已有交接。文档应让接手者在没有原会话的情况下复现问题：

1. 链接工单和已合入的 PR，列出已解决、剩余及尚未复现的断言，说明为何需要扩大设计范围。
2. 按上表记录基线、命令、运行边界和原始证据路径，摘录关键日志及行号。未运行的组合明确标记，原始日志保留在证据目录。
3. 标出源码入口、已确认的根因、待验证假设、尝试过的方案及风险，列出接手者需要决定的问题。
4. 明确允许改动的范围、必须保持的行为、验收断言和直接关联回归。检查内容已脱敏，向用户报告文件路径；工单只同步项目结论和剩余范围。

## 回归故障定位

先在原始日志中找 `Launching:`。核对 QEMU 的 `-kernel` 直接指向本轮 ELF，公开盘使用 `-snapshot`，产物目录没有裸内核 `.bin`。对实际加载的文件执行 `readelf -hlW <ELF>`，比较入口和首个 `LOAD` 的 `PhysAddr`。`make all` 的产物名分别为 `kernel-rv` 和 `kernel-la`。

| 架构 | 入口 | 首个 `LOAD` 物理地址 |
|---|---:|---:|
| RV | `0x80200000` | `0x80200000` |
| LA | `0x200040` | `0x200000` |

进入 LTP 后，按 [Runner](../../runner/src/main.rs) 的输出顺序核对同一 libc、同一用例。`RUN LTP CASE` 表示开始尝试启动；`TIMEOUT LTP CASE` 表示观察到限时；`FAIL LTP CASE <名称> : <状态>` 记录组长的实际退出状态，状态可以为 0。Runner 在回收组长并确认同一会话清组后才发布状态行；若清组或监控出错，已取得的真实状态仍输出一次，随后停止后续测试；未回收组长时不输出伪造状态。判断断言结果时查看原始 `TPASS`、`TFAIL`、`TBROK` 和跳过记录。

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

RV 和 LA 默认串行运行时，先跑完 Lua、netperf 和两套 libc 的 LTP，再运行两套 lmbench，最后运行两套 iperf，避免 lmbench 标定或 iperf 连接停滞影响 LTP。若 LTP 监控异常导致停组，lmbench 和 iperf 也不会启动。UnixBench 仅在显式选择 `unixbench_testcode.sh` 时运行。定向过滤和分片不受此顺序影响。`make all` 默认使用[竞赛清单](ltp-runner-design.md#竞赛清单)，`make all LTP_PROFILE=full` 和本地 `just test-full` 使用全量路径。

默认测试从只读辅助盘启动 [Rust Runner](ltp-runner-design.md)，每项限时 30 秒。`TIMEOUT LTP CASE` 记录到期事件；若此时组长已经退出，`exit may have raced` 表示无法判断退出和到期的先后，取得真实退出状态并确认清组后才发布 `FAIL LTP CASE` 并继续。`FAIL LTP CASE` 沿用原脚本的状态格式，内部断言需结合原始输出判读。监控出错、状态或清组无法确认时停止后续测试；已取得的真实状态仍如实输出一次。

### LTP 验证入口

竞赛清单核验与无过滤完整回归分别记录。前者检查实际嵌入的 `runner/contest.txt`、清单内断言和后续测试组；后者覆盖公开盘默认调度。两项都要求时，分别保留运行证据。

只需要竞赛前序时，用 `just xtest --json prefix la --libc musl --stop-after futex_wait01`。指定 `rv` 或 `la`；默认 `musl`，选 `glibc` 先跑完整 musl。保留竞赛清单、快照和原生用例期限，`--timeout` 限制整次构建与运行。远程执行时订阅 stderr 的 `^XTEST_TARGET `（不要把 stderr 全部重定向到文件）。匹配目标状态后先写 `target.json` 并通知，再限时清理本次任务；通知表示拿到状态，不表示通过。`--results-dir` 下独立的 `prefix-*` 目录保留 `serial.log`、`timeline.log` 和最终 `status.json`。退出 0 表示目标严格通过，2 表示目标未通过，1 表示执行异常或取消。前序其他项可能失败；不导入索引，不替代整组回归。

| 入口 | 验证范围 |
|---|---|
| 宿主机 `just xtest contest compare`（[计划与参数](xtest-guide.md#索引与历史查询)） | 使用 `LTP_PROFILE=contest` 串行对照 RV、LA 的基线与目标清单，核对 `contest-report.json` |
| 宿主机 `just test-full rv` 或 `just test-full la` | 直接调用 `xtest full`，在固定容器执行无过滤流程并检查 [Runner](ltp-runner-design.md) 执行完整性 |
| 容器内无过滤 `just test rv` 或 `just test la` | 运行完整默认调度，手工核对串口与产物 |
| `just test` 的 `ltp:` 过滤和 `just test-shards` 的 LTP 分片（含 `ltp-batch:`） | 直接运行选中程序，绕过默认 Runner 的限时和清组流程 |

`just test-full` 每次验证一个架构，使用公开盘快照。`FULL_TIMEOUT` 为默认流程包含容器内构建与客体运行在内的整轮调用秒数（默认 86400，可用 `--timeout` 覆盖），可用 `MEM`、`SMP` 指定资源。LA 自动选择空闲转发端口，也可指定 `HOSTFWD_PORT`。运行前确认固定镜像和测试盘已就绪。程序打印 `Campaign:` 根目录，每个 attempt 运行 ID 目录中的 `inputs.json` 列出未跟踪文件；用 `--input <相对路径>` 逐个将未跟踪的构建输入加入该 attempt 的 `combined.patch`。

宿主机自动化直接使用 `just xtest` 或构建后的 `xtest` 子命令，不再经过旧参数适配脚本：

```sh
just xtest run rv --libc musl getpid01 fork01
just xtest probe la --libc glibc --guest /path/to/probe.sh
just xtest full rv --patch /path/to/first.patch --patch /path/to/second.patch
just test-full rv --patch /path/to/first.patch --patch /path/to/second.patch
```

`run` 在同一客体里按指定顺序为每项创建独立临时目录，链接原盘文件，逐项启动真实 Runner。`probe --guest` 将脚本放入私有辅助盘副本，客体在选定 libc 目录运行 `/bin/sh`，`$1` 是该目录的绝对路径，脚本应返回 0。`summary.json` 的 `mode` 区分 `runner`、`guest` 和默认的 `full`；定向结果只用于工单验证，不替代完整回归或平台回分。

`--patch` 在当前仓库旁创建分离工作树，先应用当前差异和指定输入，再依次应用补丁，冲突即停。工作树和证据保留供核对，`inputs.json` 记录补丁顺序、来源和 SHA-256。缺盘时硬链接主工作树的对应盘，要求同一文件系统。组合运行结束后可在该工作树核对 `git diff --binary HEAD` 与 `combined.patch`。

QEMU 启动后，串口首次出现以 `panicked at ` 开头的行时，脚本继续采集 2 秒回溯，再终止本轮命令组并判为未完成。原始日志保留采集期间的全部输出。`summary.json` 的 `first_panic` 记录首次 panic 的原始行号、源码位置和可用的下一行摘要，结合 `last_ltp_case` 定位现场。

单项 LTP 启动后 60 秒宿主时间仍未收到状态时，时间线和 `stalls` 记录提醒。客体时钟可能较慢，提醒不改变 Runner 限时、退出状态或调度顺序。

`summary.json` 的 `complete` 要求宿主成功退出、QEMU 快照直载预期地址的 ELF、产物目录无 `.bin`、两套 libc 的 LTP 按盘上清单逐项启动并取得唯一状态、lmbench 和 iperf 各按 musl、glibc 的顺序启动并结束，且没有异常停组。缺项、重复、乱序或中断均返回非零。先查 `errors`、`last_group` 和 `last_ltp_case`，再按时间线回看原始日志。`nonzero` 与 `timeouts` 可以重叠；内部断言需另读原始输出，`complete` 不代表全部通过或平台得分。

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

原始 lmbench 日志或证据目录用[汇总脚本](../../scripts/lmbench_report.py)提取指标并对照前后版本：

```sh
python3 scripts/lmbench_report.py /tmp/opencode/<任务>/logs
python3 scripts/lmbench_report.py --base /tmp/opencode/<任务>/base --target /tmp/opencode/<任务>/candidate
python3 scripts/lmbench_report.py --base <基线目录> --target <候选目录> --json
```

脚本只汇总日志中的实测指标（中位数、范围和差值），校验组标记与日志完整性；不计算平台得分，也不替代平台回分。
