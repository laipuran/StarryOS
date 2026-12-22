# 测试与评测

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [2026 中西部与华南区域赛初赛评测结果](contest-results.md)：内核实现赛道的评分汇总与全部样例结果。
- [竞赛评分与性能分析](contest-analysis.md)：评分模型、双架构时间预算与优化收益。
- [本地测试逐项结果](local-test-results.md)：基于公开测试盘的 RISC-V 与 LoongArch 本地用例状态。
- [GitHub Issues](https://github.com/laipuran/StarryOS/issues)：测试问题、复现证据和验收进度。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。
- [回归故障定位](#回归故障定位)：从启动参数、Runner 标记和首个异常定位内核代码。
- [xtest 工作流规格](xtest.md)：任务隔离、证据判定、历史查询与竞赛清单准入。

## 宿主机 xtest

在仓库根目录构建独立的 Linux 宿主工具。宿主需具备 stable Rust、C 编译器和 `tools/xtest/Cargo.lock` 对应的 Cargo 缓存。SQLite 随宿主依赖构建。执行回归另需固定开发镜像和对应架构的公开盘。

```sh
cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline
xtest=tools/xtest/target/debug/xtest
"$xtest" run rv --libc musl timerfd_create01 timerfd02
"$xtest" scan la -j 2 ltp-batch:musl:open10,openat01
"$xtest" probe rv tests/probes/pipe-atomicity.c
```

Just 提供同一工具的日常入口，按需触发离线构建；参数原样传给 `xtest`：

```sh
just xtest run all --libc both timerfd_create01 timerfd02
just xtest probe rv tests/probes/pipe-atomicity.c
just xtest contest plan --rev HEAD --case timerfd02
```

`just xtest` 等价于在仓库根目录执行 `cargo +stable run --quiet --manifest-path tools/xtest/Cargo.toml --locked --offline -- ...`，不经过旧的 Python/Shell 宿主适配包装。直接 CLI 与 Just 的参数、输出和退出码相同；`run`/`full` 自动打印的 `xtest report <运行 ID>` 查询命令以二进制名 `xtest` 开头，使用 Just 时可改成 `just xtest report ...`，或将构建出的二进制加入 `PATH`/定义并使用 `"$xtest"`。执行类和索引命令需在仓库根目录运行（执行类命令检查 `scripts/full_run.py`，默认索引按 Git 公共目录定位）。

### 最短闭环

定向修复先跑最小组合；命令结束即可看到自然语言结果（中文状态、`TPASS`/`TFAIL`/`TBROK`/`TCONF`/`TWARN` 断言计数、原始日志行范围和失败断言行原文），默认自动导入索引并给出下一条 `report` 命令：

```sh
just xtest run all --libc both ppoll01 epoll_create02
```

stdout 形如（进度行只写 stderr；每个 attempt 完成并成功导入时立即输出其运行 ID 与 `report` 命令，末尾再输出各 attempt 摘要和最终结果，不再重复打印导入信息）：

```text
Campaign: /tmp/opencode/campaign-<campaign-id>
已导入：/tmp/opencode/campaign-<campaign-id>/<run-id>
运行 ID：<run-id>
  xtest report <run-id>
运行 <run-id>（runner） · 测试完成（执行覆盖完整） · 源码 <rev> · 证据目录 /tmp/opencode/campaign-<campaign-id>/<run-id>
ltp-musl：预期 2 项，已启动 2 项，已取得状态 2 项，未完成 0 项，未启动 0 项
  [rv musl] epoll_create02: 失败 TPASS=0 TFAIL=2 TBROK=0 TCONF=1 TWARN=0 exit=33 rv.log:<起>-<止>
    TFAIL rv.log:<行>: ...
    ...
结果：测试完成，但存在测试失败（退出码 2）
```

全部通过/仅跳过时标题仍显示“测试完成（执行覆盖完整）”，结果行为 `结果：测试完成，全部用例通过或跳过（退出码 0）`；存在失败断言时额外展开前 5 条 `TFAIL`/`TBROK`/`TWARN` 原始行并提示剩余条数，超过 5 条或需要完整内容时用 `report` 查询。默认文本输出不再打印 `complete=True` 之类的机器自述；`summary.json` 的 `complete` 布尔值、原始日志、`report --json`/Run JSON 字段和查询语义保持兼容。

查询时直接运行摘要打印的命令，或按需使用 Campaign 根目录或单个 attempt 证据目录：

```sh
just xtest report <运行 ID>               # 等价于摘要中打印的 xtest report 命令
just xtest report <Campaign 根目录>       # 按 attempt 顺序查看已导入的整轮结果
just xtest report <attempt 证据目录>      # 直接从原件读取，不要求也不创建数据库
just xtest import <Campaign 根目录>       # 重导/补导入并打印运行 ID 与证据路径
```

`report` 查询成功本身退出 0，即使结果包含失败项；判断通过/失败看每个用例的 outcome、断言计数、失败原文和 `run`/`full` 的退出码。`complete` 和“测试完成（执行覆盖完整）”只表示执行覆盖完整，不代表断言全部通过或平台得分。

`run`/`full` 的退出码与 `exit_class`：

- `0` / `success`：执行完整，且所有用例为 `passing`/`skipped`/`partial_skip`；纯 `TCONF` 跳过显示为 `skipped`，不按断言失败处理。
- `2` / `test_failure`：执行完整，但存在 `failed`/`timeout`/`warning`/`no_assertions`/`cleanup_unknown`/`conflict` 等测试失败结果。
- `1` / `cancelled`：收到取消/中断信号；保留既有进程退出码契约 `1`。
- `1` / `infrastructure_failure`：执行不完整、宿主子进程失败、源树冲突、缺 manifest/证据无法解析、`run` 预检失败、自动导入失败或其他基础设施错误。

### 复核原件与重跑

```sh
just xtest verify "$campaign"
just xtest --json verify "$attempt"
just xtest replay "$attempt" --quiet
just xtest diff "$before" "$after"
```

- `verify` 直接读取 `run` / `full` 的单个证据目录或 Campaign 根目录，无需导入数据库。核对覆盖、断言、清组、源码与产物冲突、快照和启动记录，报告首个异常。`--json` 查看 `data.verdict`、`data.first_anomaly`、`data.attempts`。退出 0 表示全部通过，2 表示有未通过项，1 表示证据冲突、不完整或输入无效。`report` 成功只表示查询成功。
- 验证的是**归档时的记录**及保留的原件，不会重读当前公开盘或检查此刻的 ELF。需要验证现存文件时按[回归故障定位](#回归故障定位)操作。`contest verify` 是竞赛清单准入检查，两者不能替代。
- `replay` 只接受单个 `run` 的 Runner 证据目录。核对原请求后，在**当前工作树**按原架构、libc、用例顺序（含重复项）新建一次运行。当前树有未跟踪的构建输入时逐个传 `--input <相对路径>`。它不执行归档命令、脚本或补丁，也不恢复旧资源配置；需要同条件对照时另核对版本、补丁、盘、内存和核数。要续跑原 Campaign 未启动的部分，使用 `run --recover`。
- 用 `diff` 对照两个 Git 版本的可比观测；相同版本的不同补丁按各自证据目录核验。

### 命令与参数

- `run <arch> <case>...`：`arch` 为 `rv`/`la`/`all`，`--libc musl|glibc|all`（`both` 为 `all` 的别名，默认 `all`；所有接受 `--libc` 的命令相同）。每个架构/libc 组合按请求顺序启动一次独立客体，重复文件名保留并按序号区分；启动客体前在准备好的容器环境（含 `--patch`/`--input` 语义）中按架构复用 `scripts/full_run.py --plan <arch>` 发现公开盘 LTP 清单，检查请求架构/libc 的全部用例是否存在。缺失时在创建/启动 QEMU 前一次性列出全部缺失名称及 arch/libc 并退出 1，不生成 Campaign 执行证据；发现命令失败或返回非法 JSON 同样按基础设施错误退出 1（`--json` 时错误仍在 stderr 和 `data.errors`）。只有 `run` 做该 LTP 文件名预检；`full`/`scan`/`resume`/`probe` 不做此预检。`--recover <Campaign 根目录>` 给原 `run` 命令追加即可复用原请求与计划，只派发未启动位置，需保持源码、参数、补丁与文件顺序一致；已启动无状态以及失败项保留在原尝试中，恢复后的子序列只证明该次实际执行的顺序。`full` 不支持 `--recover`，完整负载需重新运行。
- `full <arch>`：走无过滤完整流程，每架构包含两套 libc；不接受 LTP 用例列表或 `--libc`，不执行 `run` 的 LTP 文件名预检，也不支持 `--recover`。
- `run`/`full` 公共参数：`--results-dir <DIR>` 先创建并规范化结果根目录，再在其下生成 `campaign-<id>`（默认 `/tmp/opencode`；无效文件路径在启动/导入前退出 1）；`--timeout <秒>` 覆盖 `FULL_TIMEOUT`（整轮执行调用含容器内构建与客体运行的宿主时限，默认 86400）；`--input <相对路径>` 可重复，把未跟踪构建输入纳入快照和 `combined.patch`；`--patch <补丁>` 可重复，在当前仓库旁创建分离工作树，依次应用当前差异、指定输入和补丁，冲突即停并保留工作树/证据供核对（`inputs.json` 记录补丁顺序、来源与 SHA-256）；`--quiet`、`--verbose`、`--no-import`、`--db <路径>` 和全局 `--json` 见下。`MEM`、`SMP`、`HOSTFWD_PORT` 等环境变量沿用原有资源语义。
- `probe <arch> <source>`：`arch` 为 `rv`/`la`/`all`；`--libc` 默认为 Unix 内置探针 `all`（两套 libc），其他探针为 `musl`；`--guest` 强制把源文件作为客体 shell 脚本（即使后缀 `.c`）；`--cflag` 可重复并替换默认 C 编译参数；`--input`/`--patch` 语义同上。仓库内 `tests/probes/pipe-atomicity.c` 和 `tests/probes/unix_abstract_bind_regression.c` 按源码路径识别为内置探针，不能与 `--guest` 同用；其他 `.c` 源作为自定义探针在容器内静态交叉编译，`--guest` 或非 `.c` 源作为 shell 脚本运行。证据默认输出到 `/tmp/opencode/full-<arch>-<8位id>/`，当前不支持 `--results-dir`、`--no-import` 或 `--timeout` 选项（内置探针时限由环境变量设置）；`--quiet`、`--verbose` 语义与其他执行命令一致。默认非 JSON 输出按目标给出 `[arch libc]`、类型（`内置探针`/`自定义探针`/`客体脚本（guest）`）、`通过`/`失败`、断言摘要、失败原因或编译错误、`证据目录：` 和 `过程日志：`；内置探针显示专用验收结果，自定义/guest 明确不套用 LTP `TPASS`/`TFAIL`/`TBROK`/`TCONF`/`TWARN` 归属。容器、编译与客体原始输出默认只写证据日志和过程日志。探针细节与校验见[探针说明](#ltp-验证入口)及下文。
- `scan <arch> [cases]...` / `resume <results.csv>`：`scan` 按架构并行分片，`resume` 从原 `results.csv` 只恢复未启动项；`resume` 用 `--arch`（默认 `all`），并读取同目录原 `manifest.json` 与分片日志。分片选择器可写完整 `ltp:<libc>:<文件名>` 或 `ltp-batch:<libc>:<逗号分隔文件名>`；裸 LTP 文件名配合 `--libc` 展开为 `ltp:<libc>:<文件名>`，默认两套 libc，显式选择器不能同时带 `--libc`。`-j/--jobs` 取 `1..=64`，默认 8；`TEST_BATCH_SIZE` 默认 32（`1..=256`）；`--timeout` 是普通脚本分片时限秒数（默认 `TEST_TIMEOUT` 或 1800），`--ltp-timeout` 是 LTP 批次时限秒数（默认 `TEST_LTP_TIMEOUT` 或 300），命令行参数优先于同名环境变量；`--results-dir` 默认 `/tmp/opencode/starryos-shards`（或 `TEST_RESULTS_DIR`），恢复/重建沿用原结果目录。`scan`/`resume` 要求 `SNAPSHOT=y`、支持 `--input`、`--quiet` 与 `--verbose`（无 `--patch`/`--no-import`，也不读写索引）；`TEST_CPU_AFFINITY=<cpu>` 将分片 VM 绑定到单个逻辑 CPU，要求并发数为 1，并使其 VM 租约与普通分片互斥。缺少原 `manifest.json`、请求位置缺行/来源冲突或旧版 CSV 会拒绝恢复；没有未完成任务时打印自然语言提示并退出 0。默认非 JSON 进度与心跳写 stderr，最终 stdout 摘要给出覆盖/完成/失败/未运行分片数量、失败分片的 arch/selector/状态/日志路径、`证据目录：`、`过程日志：`、`结果清单：` 与下一步，不再整段倾倒 `summary.txt`；构建失败、finish 失败、恢复拒绝也给出自然语言结论和下一步（失败保留原有非零退出码，`summary.txt` 原件与 JSON `summary` 字段不变）。退出码 `0` 对应 `success`；非零时结合 `exit_class` 判读：信号中断为 `cancelled`（退出码 `128+signal`），已启动分片非零/超时/覆盖失配等分片执行失败为 `shard_failure`（退出码 1），构建失败、finish 失败、资源保护/准入中止以及参数/恢复/证据拒绝为 `infrastructure_failure`（退出码保留实际失败码：早期拒绝/构建失败按实际或 1，资源保护/准入中止或单独 finish 失败等路径为 2）；多个原因同时存在时按 `cancelled` > `infrastructure_failure` > `shard_failure` > `test_failure` > `success` 聚合。查询时结合 `results.csv`、日志与 `shards[].status` 判读；分片进程退出状态不代表内部断言全部通过。
- 共用约束：所有执行类命令使用公开盘快照（`scan`/`resume` 和内置探针要求 `SNAPSHOT=y`，`run`/`full`/其他探针强制容器使用快照）；在本轮结束前保持源码不变，同一工作树的独立构建或回归会被拒绝，并行开发使用不同 worktree。`--input` 只纳入未跟踪输入，`--patch` 只在隔离工作树生效；当前不支持自动创建或修改 Git 提交/远端工单。

### 进度、结果目录与索引

**准备慢时**，用 `XTEST_TIMING=1 just xtest run rv --libc both open10` 在 stderr 查看阶段耗时。`run` 和 `full` 正常收尾时会尝试在 Campaign 根目录保存 `timings.json`，恢复执行另存 `timings-<本轮标识>.json`。计时不参与证据判定；中途退出可能没有计时文件。

- `phases` 汇总预检 `preflight`、准备 `prepare`、启动前核对 `pre_launch` 和容器执行 `execute`，`events` 可区分各组。容器执行还包括构建和证据采集，不是纯客体耗时。
- `disk_digest` 是准备和启动前核对中的读盘时间，不要重复相加。`full_hashes`、`cache_hits`、`hashed_bytes` 分别是完整读盘次数、准备阶段复用次数、实际哈希字节数。同轮同架构的两个 libc 可复用初始盘摘要；每次启动前仍独立重算，恢复或新运行重新建立基线。

所有执行命令默认不把构建、容器、QEMU 或其他子进程的原始 stdout/stderr 刷到终端，原始内容保留在证据日志与过程日志中（`run`/`full` 每个 attempt 的 `process.log`，`scan`/`resume` 证据目录的 `process.log`，`probe` 每个目标的 `process.log`）。`run`/`full` 默认在每组实际启动前后向 stderr 输出简洁进度，包含 `[arch libc]`（`full` 为 `[arch full]`）、第几组/总组数、选用例数、执行完成状态/退出码和耗时；`scan`/`resume` 默认在 stderr 输出清单、构建、开始分片、分片完成和收尾进度，最终 stdout 摘要给出覆盖与失败分片详情。`probe` 默认在 stderr 输出目标开始/结束进度、在 stdout 输出每个目标的自然语言摘要。长任务等待（`run`/`full` 子进程、`scan`/`resume` 调度/构建/收尾、`probe` 客体执行）在 stderr 周期性输出带 `已耗时` 和当前阶段/任务信息的自然语言心跳，默认每 30 秒一次；测试或需要缩短间隔时可设置 `XTEST_HEARTBEAT_INTERVAL_SECS`（正数秒，可为小数），该变量只改变心跳频率，不改变超时、取消、资源租约、任务锁或原始日志。`--verbose` 把容器、构建、子进程与客体原始输出实时写到 stderr（同时仍写入过程日志）；`--quiet` 抑制默认进度与心跳，只保留最终结果摘要和失败/错误所需诊断。`--quiet` 与 `--verbose` 可以同时使用，此时省略进度与心跳但仍输出原始过程日志；内部 quiet 调用同样不输出进度与心跳。`--json` 模式下 stdout 只保留一个 JSON 文档，进度、心跳、`证据目录：` 等人类诊断、错误与 `--verbose` 过程日志都写 stderr。`--no-import` 与进度/详细输出互不影响。

`run` 和 `full` 在每个 attempt 完成后立即用原始证据加载并导入索引（不等待整轮结束），成功时在非 JSON 输出中立即打印该 attempt 的 `已导入：` 证据目录、`运行 ID：` 和可直接复制的 `xtest report <运行 ID>` 命令；使用自定义 `--db <路径>` 时自动导入使用该索引，打印的 `report` 命令也带相同的 `--db`（默认索引命令不带）。最终汇总不再重复打印这些已导入信息；`--json` 模式 stdout 不输出这些人类文本，只在最终文档的 `attempts[].import` 与 `report_command` 中反映全部结果。索引默认位于 `${XDG_STATE_HOME:-$HOME/.local/state}/starryos/xtest/`，按 Git 公共目录区分。使用自定义 `--results-dir <DIR>` 时，最终 Campaign/证据路径、摘要和导入索引中的目录都使用该规范化结果根目录，自动导入后的查询命令仍可直接对自定义目录下的运行生效。`--no-import` 显式跳过自动导入，但仍保留原始证据和自然语言摘要，之后可手工 `import`。单个 attempt 自动导入失败（坏 manifest、数据库不可打开或写入失败等）只把该 attempt 标记为 `import.status=failed` 并保留原始证据与错误，后续 attempt 继续执行；最终退出分类仍按基础设施失败处理为 1（优先于测试失败），stderr 给出重新导入提示，测试摘要仍会输出。自动导入成功不改变测试执行退出码（完整执行仍为 0 或 2，不完整仍为 1）。中断、取消或后续 attempt 基础设施失败时，此前已完成 attempt 已各自入库可直接按运行 ID 查询。`--db` 同时用于 `import`、`report`、`history`、`status`、`diff` 和 `contest` 查询；`scan`/`resume`/`probe` 不读写索引。

`"$xtest" import <目录>...` 既接受单个证据目录，也识别 `Campaign:` 根目录并按 attempt 顺序逐个导入其中的合法 attempt，多个目录混合传入时逐个处理；任一目录或 attempt 导入失败都会在 stderr 输出错误并返回非零（导入命令失败返回 3）。`"$xtest" report <单个 attempt 证据目录>` 直接在打开索引前用原件加载并展示，不要求数据库存在也不创建默认或指定的 `--db`；目录无效或缺失时明确报错。`"$xtest" report <Campaign 根目录>` 按 attempt 顺序读取已导入的所有 run，文本摘要与单个 `report` 一致；`report <运行 ID>` 通过索引查询。对运行标识、单个证据目录或 Campaign 根目录的 `--json` 均使用统一信封（见下节），运行标识和单个证据目录的 `data` 为单个 Run 记录（含 `attempts[].outcome`），Campaign 根目录的 `data` 包含 `directory`、`campaign_id`、`plan_id` 和按顺序排列的 `attempts`（每项含 `number`、`path`、`run`）。缺少运行标识、尚未导入或目录不是有效证据/Campaign 根目录时会明确报错；Campaign 尚未导入时的提示会带 `import` 命令。

`run` 和 `full` 启动客体前把执行计划写到 `Campaign:` 根目录：`campaign.json` 保存计划关联，`attempts/<序号>.json` 记录 attempt 顺序，每个 attempt 的原始证据位于对应运行 ID 子目录；`probe` 和 `scan`/`resume` 打印的 `证据目录：` 是单份证据目录。用 `"$xtest" campaign <Campaign 根目录>` 从原件重建请求顺序、首次结果和后续尝试（输出直接 JSON，不读写索引）。保留整个目录，重复文件名按原始序号区分。`scan` 和 `resume` 由宿主 Rust 调度器制定请求计划，容器内复用原有清单读取、内核构建和产物校验；不同工作树的实例在 `/tmp/opencode/starryos-xtest-resources` 协调 VM 内存、任务名额和 LA 转发端口，退出或异常终止后由文件锁释放租约；使用 `TEST_CPU_AFFINITY` 的时序实验与普通 VM 互斥。恢复保留原结果目录的全部日志和清单，只把未启动后缀写入新运行目录；普通脚本按原完成状态续排，LTP 已启动未完成项留在原尝试，缺原件或清单冲突时拒绝恢复。结果目录中的 `manifest.json` 记录源码、容器、构建摘要和请求清单，`results.csv` 记录每个分片的覆盖与恢复来源。`just test-full` 直接调用 `xtest full`，`just test-shards` 直接调用 `xtest scan/resume`，任务锁由 Rust 与最小 `scripts/task-lock.sh` 共同维护；旧 `regression.py`、`test-shards.sh` 和探针包装脚本已移除。`scripts/` 中剩余的 Python/Shell 只承担容器、镜像、QEMU、构建及容器内低层准备。`scan`/`resume` 按 `requests` 逐位置核对所选架构的记录，缺行视为状态未知并停止恢复；缺少请求计划或 `recovery_of` 列的旧证据可用 `import` 查询历史。

### JSON 输出（权威字段）

`--json` 是全局选项，可放在子命令之前或之后。`run`、`full`、`scan`、`resume`、`probe` 以及 `report`、`import`、`history`、`status`、`diff`、`contest` 的 JSON 输出都向 stdout 写且只写一个文档（`campaign` 的覆盖重建输出自身的 JSON 对象）：

```json
{"schema_version": 1, "rules": "<RULES>", "data": ...}
```

`rules` 是当前解析/判定规则版本常量；`data` 的具体形状由命令决定，以下为稳定字段（新增字段可能追加，调用方按字段名读取）：

**`run` / `full` 的 `data`**：`campaign`（字符串路径）、`campaign_id`、`plan_id`、`mode`（`runner` 或 `full`）、`exit_code`、`exit_class`、`errors` 和按执行顺序排列的 `attempts`。每个 attempt 含 `number`、`run_id`、`path`、`arch`、`libc`（`full` 为 `null`，实际列表见 `libcs`）、`libcs`、`mode`、`complete`、`outcome`（attempt 级：`passing`/`failed`/`incomplete`；启动失败或证据不可解析为 `incomplete`）、`errors`、`log`（实际存在的原始 attempt 日志路径，否则 `null`）、`process_log`、`import`（`status` 为 `imported`/`failed`/`not_imported`，附 `id` 与 `error`）、`report_command`（未导入或导入失败为 `null`）和 `cases`。每个 case 含 `name`、`arch`、`libc`、`ordinal`、`outcome`（用例级枚举：`passing`、`skipped`、`partial_skip`、`failed`、`timeout`、`warning`、`no_assertions`、`cleanup_unknown`、`conflict`、`incomplete`、`not_run`）、`exit`、`timeout`、`cleaned`、`assertions`（`TPASS`/`TFAIL`/`TBROK`/`TCONF`/`TWARN` 计数）、`log`/`start`/`end`（原始日志文件名与起止行）、`failures`（每条含 `kind`、`log`、`line`、原文 `text` 或读取 `error`）和 `errors`。每个 attempt 完成后立即自动导入并在此结构中反映结果，单个 attempt 导入失败时仅该 attempt 为 `import.status=failed` 且后续 attempt 继续执行。使用自定义 `--db` 时 `report_command` 带相同 `--db`；`--no-import` 时 `import.status=not_imported` 且 `report_command` 为 `null`；自动导入失败时对应 attempt 的 `import.status=failed` 并保留错误，最终退出分类按基础设施失败处理。调度/预检等早期失败也输出同一信封，`data` 为 `campaign`/`campaign_id`/`plan_id` 为 `null`、`attempts` 为空、`errors` 含原因、`exit_code` 为 1、`exit_class` 为 `infrastructure_failure`。

**`scan` / `resume` 的 `data`**：`mode`（`scan`/`resume`）、`evidence`、`run_id`、`plan_id`（可 `null`）、`resumed_from`、`source_results_csv`、`exit_code`、`exit_class`、`no_unfinished_shards`、`errors`、按计划顺序排列的 `requests`（每项含 `arch`、`selector`、`log`、`recovery_of`）、按 `results.csv` 实际记录排列的 `shards`（每项含 `arch`、`selector`、`status`、`return_code`、`duration_s`、`log`、`log_path`、`recovery_of`、`ltp_outcomes`、`ltp_errors`、`errors`）以及 `summary`、`summary_path`、`results_csv`、`manifest_path`、`process_log`。没有覆盖记录时不伪造覆盖率，`ltp_outcomes` 为 `null`；`log_path`、`summary_path`、`results_csv`、`manifest_path` 在文件存在时为实际路径，否则为 `null`。没有未完成任务时 `no_unfinished_shards=true`、`run_id=null`、`requests=[]`、`shards=[]` 且退出 0；缺少原件、分母缺行、恢复来源冲突、`SNAPSHOT` 不是 `y` 或旧版 CSV 拒绝恢复时仍输出同形合法 JSON 错误文档并退出非零。

**`probe` 的 `data`**：`mode`（`probe`）、`source`、`guest`、`cflags`、`builtin`（`pipe`/`unix`/`null`）、`exit_code`、`exit_class`、`errors` 和按架构/libc 顺序排列的 `targets`。每个 target 含 `arch`、`libc`、`evidence`、`run_id`、`source`、`cflags`、`guest`、`builtin`、`kind`（`builtin`/`custom`/`guest`）、`exit_code`、`exit_class`、`errors`、原始 `manifest`/`summary`、`status`（含 `complete`、`host_exit`、`guest_status`、`launch_check`、`snapshot`、`qemu_snapshot`、`mode`、`source_conflict`、`artifact_conflicts`）、`compile`（`compile.json` 的 `command`/`exit`/`binary_sha256`/`error`，guest 为 `null`）、`assertions`（内置探针专用验收的 `status` 为 `passed`/`failed`、`kind`、`errors`；自定义/guest 为 `not_applicable`，不套用 LTP 五类断言计数）、`log`、`compile_log` 与 `process_log`。编译失败、客体非零、日志/清单/摘要缺失或内置断言失败都保留目标结果、输出结构化错误并退出非零；某个目标失败时停止后续目标但保留此前已完成的目标。

**退出码与 `exit_class`**：所有执行 JSON 的 `data.exit_code` 与进程退出码一致；顶层 `exit_class` 与 probe `targets[].exit_class` 由内部执行状态直接产生，不按命令模式或数字退出码反推。稳定取值为 `success`、`test_failure`、`shard_failure`、`infrastructure_failure`、`cancelled`：

- `run`/`full`：`exit_code` 为 `0`/`2`/`1`，分别对应 `success`、`test_failure`、`infrastructure_failure`；信号取消分类为 `cancelled`，保留进程退出码 `1`。
- `scan`/`resume`：`0` → `success`；信号取消 → `cancelled`（`128+signal`）；已启动分片非零/超时/覆盖失配等导致 dispatch 失败 → `shard_failure`（退出码 1）；构建失败、finish 失败、资源保护/准入中止、恢复/参数/证据拒绝 → `infrastructure_failure`（保留实际失败码）。
- `probe`：成功 → `success`；信号取消 → `cancelled`（`128+signal`）；编译失败、证据缺失/畸形、基础设施失败或内置检查无法完成（如缺少日志或 launch 证据不符）→ `infrastructure_failure`；客体退出非零、自定义断言失败或内置专用断言失败 → `test_failure`（非零退出码保持真实失败值，通常为 1）。多目标整体取最合适的失败分类，target 各自保留自己的 `exit_class`，进程退出码与顶层结果一致。
- 同一结果存在多个原因时按 `cancelled` > `infrastructure_failure` > `shard_failure` > `test_failure` > `success` 聚合。失败/取消/恢复拒绝/探针失败的早期文档也保留同形合法 JSON 及一致的 `exit_class`。

`run`/`full` 的 `summary.json`、原始日志以及 `report --json` 的 Run 字段语义不变，failure 时仍尽量保留合法 JSON 和真实退出码。

**stdout 纯净与诊断**：`--json` 模式下 stdout 只包含上述文档，不含 ANSI、进度、心跳、`Campaign:`/`证据目录：`、人类摘要、`已导入`/`结果：` 文本或 `--verbose` 过程日志；这些诊断以及错误信息都写 stderr，子进程原始输出默认只写过程日志或证据日志、`--verbose` 实时写到 stderr。失败（包括预检、证据解析、自动导入、scan 恢复拒绝、probe 编译/断言失败）仍输出合法 JSON 并保留退出码；调度前的 clap 参数解析错误仍按常规打印 stderr 文本并退出 2，不保证 JSON。

最小 `jq` 示例（管道中需用 `set -o pipefail` 或检查 `${PIPESTATUS[0]}` 保留 `xtest` 的真实退出码）：

```sh
just xtest --json run rv --libc musl ppoll01 |
  jq -r '.data.attempts[].cases[] | select(.outcome != "passing" and .outcome != "skipped" and .outcome != "partial_skip") | [.arch, .libc, .name, .outcome, ("TFAIL=" + (.assertions.TFAIL|tostring)), (.log + ":" + (.start|tostring) + "-" + (.end|tostring))] | @tsv'
just xtest --json report <运行 ID> |
  jq -r '.data | "\(.id) complete=\(.complete)"'
just xtest --json scan rv --results-dir /tmp/opencode/shards ltp-batch:musl:open10,openat01 |
  jq -r '.data | "class=\(.exit_class) exit=\(.exit_code)", (.shards[] | [.arch, .selector, .status, .return_code] | @tsv)'
just xtest --json resume /tmp/opencode/shards/shards-<id>/results.csv --results-dir /tmp/opencode/shards |
  jq -r '.data | "mode=\(.mode) resumed_from=\(.resumed_from) class=\(.exit_class) exit=\(.exit_code)"'
just xtest --json probe rv tests/probes/pipe-atomicity.c |
  jq -r '.data.targets[] | [.arch, .libc, .kind, .exit_class, .assertions.status, (.compile.exit|tostring), .log] | @tsv'
```

### 索引与历史查询

索引按 Git 公共目录区分。`status` 和清单查询复核目标树参与判定的原件，`diff` 复核可比较版本的原件。其他版本的 `stale` 引用来自索引，需要核实历史文件时使用 `report` 或 `history`。先将需要长期保留的目录完整归档，相同内容在新路径或重复导入不会增加样本，重导会更新位置。

```sh
"$xtest" import <证据目录或 Campaign 根目录>...
"$xtest" report <运行标识或 Campaign 根目录>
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

`report` 文本中的“执行覆盖完整”和 JSON 的 `complete` 只表示执行覆盖；`--json` 给出各类断言和失败断言的原始行号。查询成功可包含失败项。分片与探针分别提供 `证据目录：` 扫描和诊断证据，使用各自打印的 `证据目录：` 目录查询或导入；`import` 也接受整个 Campaign 根目录。旧日志缺来源或环境指纹时，`history` 可查观测值，准入仍要求补证。`contest candidates` 默认只显示候选，`--explain` 同时显示阻止原因。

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

`contest compare` 要求当前工作树干净、HEAD 与计划提交一致且原始清单字节未变。它按 RV 基线、RV 目标、LA 基线、LA 目标串行执行竞赛 profile 对照，每次运行持有跨工作树时序独占租约；目标变体只通过临时补丁替换 `runner/contest.txt`。输出目录保存四轮 Campaign 原件、`manifest.patch` 和 `contest-report.json`。报告逐项给出 `isolated_timing`、`matched_build_inputs`、`snapshot`、`loaded_elf`、`embedded_manifest`、`full_prefix_and_disk_order`、`unique_status`、`strict_additions`、`cleanup`、`existing_coverage_and_assertions`、`following_groups`、`total_and_ltp_time`、`confirmed_budget_margin` 的判定与原始证据位置；新增项须在四组合严格通过，既有项不得退化、丢覆盖或减少断言，lmbench、iperf 必须各按 musl、glibc 的顺序完成。

`contest verify` 重算计划并复核预算确认和工作树，按报告定位四轮原件，重新执行串行判定。完整通过的串行对照可以补足候选缺测；所选条件下的正反证据冲突和原件冲突仍需人工复核。缺少对照、并发干扰、原件变化或任一检查失败时列出阻止原因并返回 1。`contest apply` 默认只预览，`--write` 在重复全部校验后，以同目录临时文件写入、fsync、原子重命名并同步目录的方式替换 `runner/contest.txt` 为已验证目标字节；计划变更、目标清单或预算变化会使其失效，不执行 Git 操作。

宿主工具测试：`cargo +stable test --manifest-path tools/xtest/Cargo.toml --locked --offline`。各测试夹具把 `XTEST_RESOURCE_DIR` 指向独立临时资源目录，模拟执行不会与正在运行的真实实验争用全局 VM/端口/时序租约；普通 `xtest` 命令未设置该测试专用覆盖时继续使用 `/tmp/opencode/starryos-xtest-resources` 并遵守全局资源限制。`just xtest`、`just test-full` 与 `just test-shards` 直接通过 `cargo +stable run` 调用 `tools/xtest`，不再经过旧的 Python/Shell 宿主适配包装。宿主工具测试验证 CLI/help/JSON/调度和索引逻辑，不启动真实固定容器或 QEMU，也不替代本文的集成评测结果、`docs_cn/testing/local-test-results.md` 或官方平台回分；真实容器/QEMU 定向与完整回归仍按本文入口及 [Runner](ltp-runner-design.md) 验证，未运行范围需在工单或 PR 中注明。当前帮助与文档只描述本仓库已实现的命令、字段和选项；未实现或未验证的能力不应按示例对外承诺。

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
| 宿主机 `just xtest contest compare`（[计划与参数](#索引与历史查询)） | 使用 `LTP_PROFILE=contest` 串行对照 RV、LA 的基线与目标清单，核对 `contest-report.json` |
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

### 定向与分片回归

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

### 计时隔离与性能回归

不同 worktree 共享宿主资源。功能验证在端口隔离、内存充足时可并行。复现 Runner 超时、停组或时间阈值失败时，优先独占逻辑核，避开同一物理核的 SMT 争用；无法隔离时，将重负载 QEMU 任务串行安排，记录宿主负载和并发情况。`contest compare` 的独占租约只协调使用同一资源目录的任务。

性能回归使用相同测试盘、虚拟机配置、宿主负载和用例顺序，多轮对比基线与候选。报告指标单位、中位数、范围及异常轮次，注明可能影响结论的调度干扰。

分片复测可用 `TEST_CPU_AFFINITY` 将分片运行器和 QEMU 绑到容器允许的单个逻辑 CPU。该选项仅适用于 `scan`/`resume`，要求并发数为 1，默认不绑核，也不改变虚拟机的 `SMP`、内核的 tick 或测试阈值。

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

原始 lmbench 日志或证据目录用[汇总脚本](../../scripts/lmbench_report.py)提取指标并对照前后版本：

```sh
python3 scripts/lmbench_report.py /tmp/opencode/<任务>/logs
python3 scripts/lmbench_report.py --base /tmp/opencode/<任务>/base --target /tmp/opencode/<任务>/candidate
python3 scripts/lmbench_report.py --base <基线目录> --target <候选目录> --json
```

脚本只汇总日志中的实测指标（中位数、范围和差值），校验组标记与日志完整性；不计算平台得分，也不替代平台回分。
