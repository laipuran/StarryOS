# 公开盘测试

[测试与评测](README.md) · [故障定位](diagnostics.md) · [分片与恢复](parallel-testing.md)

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

RV 和 LA 默认串行运行时，先跑完 Lua、netperf 和两套 libc 的 LTP，再运行两套 lmbench，最后运行两套 iperf，避免 lmbench 标定或 iperf 连接停滞影响 LTP。若 LTP 监控异常导致停组，lmbench 和 iperf 也不会启动。UnixBench 仅在显式选择 `unixbench_testcode.sh` 时运行。定向过滤和分片不受此顺序影响。`make all` 默认使用[竞赛清单](../tools/ltp-runner.md#竞赛清单)，`make all LTP_PROFILE=full` 和本地 `just test-full` 使用全量路径。

默认测试从只读辅助盘启动 [Rust Runner](../tools/ltp-runner.md)，每项限时 30 秒。`TIMEOUT LTP CASE` 记录到期事件；若此时组长已经退出，`exit may have raced` 表示无法判断退出和到期的先后，取得真实退出状态并确认清组后才发布 `FAIL LTP CASE` 并继续。`FAIL LTP CASE` 沿用原脚本的状态格式，内部断言需结合原始输出判读。监控出错、状态或清组无法确认时停止后续测试；已取得的真实状态仍如实输出一次。

## LTP 验证入口

竞赛清单核验与无过滤完整回归分别记录。前者检查实际嵌入的 `runner/contest.txt`、清单内断言和后续测试组；后者覆盖公开盘默认调度。两项都要求时，分别保留运行证据。

要保留目标用例之前的运行顺序，使用 [xtest prefix](../tools/xtest/reference.md#竞赛前序)。它在取得目标状态后停止，不能代替完整回归。

| 入口 | 验证范围 |
|---|---|
| 宿主机 `just xtest contest compare`（[计划与参数](../tools/xtest/reference.md#竞赛清单计划)） | 使用 `LTP_PROFILE=contest` 串行对照 RV、LA 的基线与目标清单，核对 `contest-report.json` |
| 宿主机 `just test-full rv` 或 `just test-full la` | 直接调用 `xtest full`，在固定容器执行无过滤流程并检查 [Runner](../tools/ltp-runner.md) 执行完整性 |
| 容器内无过滤 `just test rv` 或 `just test la` | 运行完整默认调度，手工核对串口与产物 |
| `just test` 的 `ltp:` 过滤和 `just test-shards` 的 LTP 分片（含 `ltp-batch:`） | 直接运行选中程序，绕过默认 Runner 的限时和清组流程 |

`just test-full` 每次验证一个架构，使用公开盘快照。`FULL_TIMEOUT` 为默认流程包含容器内构建与客体运行在内的整轮调用秒数（默认 86400，可用 `--timeout` 覆盖），可用 `MEM`、`SMP` 指定资源。LA 自动选择空闲转发端口，也可指定 `HOSTFWD_PORT`。运行前确认固定镜像和测试盘已就绪。程序打印 `Campaign:` 根目录，每个 attempt 运行 ID 目录中的 `inputs.json` 列出未跟踪文件；用 `--input <相对路径>` 逐个将未跟踪的构建输入加入该 attempt 的 `combined.patch`。

涉及外部补丁时，按 [xtest 构建输入](../tools/xtest/reference.md#构建输入与运行参数)准备独立工作树。缺盘时从主工作树硬链接对应镜像，要求同一文件系统且开启快照。核对 `git diff --binary HEAD` 与 `combined.patch`，确认实际使用的差异。

## 完整回归的结束条件

QEMU 启动后，串口首次出现以 `panicked at ` 开头的行时，脚本继续采集 2 秒回溯，再终止本轮命令组并判为未完成。原始日志保留采集期间的全部输出。`summary.json` 的 `first_panic` 记录首次 panic 的原始行号、源码位置和可用的下一行摘要，结合 `last_ltp_case` 定位现场。

单项 LTP 启动后 60 秒宿主时间仍未收到状态时，时间线和 `stalls` 记录提醒。客体时钟可能较慢，提醒不改变 Runner 限时、退出状态或调度顺序。

`summary.json` 的 `complete` 要求宿主成功退出、QEMU 快照直载预期地址的 ELF、产物目录无 `.bin`、两套 libc 的 LTP 按盘上清单逐项启动并取得唯一状态、lmbench 和 iperf 各按 musl、glibc 的顺序启动并结束，且没有异常停组。缺项、重复、乱序或中断均返回非零。先查 `errors`、`last_group` 和 `last_ltp_case`，再按时间线回看原始日志。`nonzero` 与 `timeouts` 可以重叠；内部断言需另读原始输出，`complete` 不代表全部通过或平台得分。
