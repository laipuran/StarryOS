# xtest 使用指南

[选择测试入口](README.md) · [复核原件与重跑](#复核原件与重跑) · [命令与参数](#命令与参数) · [JSON 输出](#json-输出) · [历史查询](#索引与历史查询)

首次使用可先读[管道探针案例](../development/verification.md)。下文命令中的 `<运行 ID>` 等尖括号字段需要整体替换为本机实际值。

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

## 从一次定向回归查到失败断言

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

## 复核原件与重跑

```sh
just xtest verify "$campaign"
just xtest --json verify "$attempt"
just xtest replay "$attempt" --quiet
just xtest diff "$before" "$after"
```

- `verify` 直接读取 `run` / `full` 的单个证据目录或 Campaign 根目录，无需导入数据库。核对覆盖、断言、清组、源码与产物冲突、快照和启动记录，报告首个异常。`--json` 查看 `data.verdict`、`data.first_anomaly`、`data.attempts`。退出 0 表示全部通过，2 表示有未通过项，1 表示证据冲突、不完整或输入无效。`report` 成功只表示查询成功。
- 验证的是**归档时的记录**及保留的原件，不会重读当前公开盘或检查此刻的 ELF。需要验证现存文件时按[回归故障定位](README.md#回归故障定位)操作。`contest verify` 是竞赛清单准入检查，两者不能替代。
- `replay` 只接受单个 `run` 的 Runner 证据目录。核对原请求后，在**当前工作树**按原架构、libc、用例顺序（含重复项）新建一次运行。当前树有未跟踪的构建输入时逐个传 `--input <相对路径>`。它不执行归档命令、脚本或补丁，也不恢复旧资源配置；需要同条件对照时另核对版本、补丁、盘、内存和核数。要续跑原 Campaign 未启动的部分，使用 `run --recover`。
- 用 `diff` 对照两个 Git 版本的可比观测；相同版本的不同补丁按各自证据目录核验。

## 命令与参数

- `run <arch> <case>...`：`arch` 为 `rv`/`la`/`all`，`--libc musl|glibc|all`（`both` 为 `all` 的别名，默认 `all`；所有接受 `--libc` 的命令相同）。每个架构/libc 组合按请求顺序启动一次独立客体，重复文件名保留并按序号区分；启动客体前在准备好的容器环境（含 `--patch`/`--input` 语义）中按架构复用 `scripts/full_run.py --plan <arch>` 发现公开盘 LTP 清单，检查请求架构/libc 的全部用例是否存在。缺失时在创建/启动 QEMU 前一次性列出全部缺失名称及 arch/libc 并退出 1，不生成 Campaign 执行证据；发现命令失败或返回非法 JSON 同样按基础设施错误退出 1（`--json` 时错误仍在 stderr 和 `data.errors`）。只有 `run` 做该 LTP 文件名预检；`full`/`scan`/`resume`/`probe` 不做此预检。`--recover <Campaign 根目录>` 给原 `run` 命令追加即可复用原请求与计划，只派发未启动位置，需保持源码、参数、补丁与文件顺序一致；已启动无状态以及失败项保留在原尝试中，恢复后的子序列只证明该次实际执行的顺序。`full` 不支持 `--recover`，完整负载需重新运行。
- `full <arch>`：走无过滤完整流程，每架构包含两套 libc；不接受 LTP 用例列表或 `--libc`，不执行 `run` 的 LTP 文件名预检，也不支持 `--recover`。
- `run`/`full` 公共参数：`--results-dir <DIR>` 先创建并规范化结果根目录，再在其下生成 `campaign-<id>`（默认 `/tmp/opencode`；无效文件路径在启动/导入前退出 1）；`--timeout <秒>` 覆盖 `FULL_TIMEOUT`（整轮执行调用含容器内构建与客体运行的宿主时限，默认 86400）；`--input <相对路径>` 可重复，把未跟踪构建输入纳入快照和 `combined.patch`；`--patch <补丁>` 可重复，在当前仓库旁创建分离工作树，依次应用当前差异、指定输入和补丁，冲突即停并保留工作树/证据供核对（`inputs.json` 记录补丁顺序、来源与 SHA-256）；`--quiet`、`--verbose`、`--no-import`、`--db <路径>` 和全局 `--json` 见下。`MEM`、`SMP`、`HOSTFWD_PORT` 等环境变量沿用原有资源语义。
- `probe <arch> <source>`：`arch` 为 `rv`/`la`/`all`；`--libc` 默认为 Unix 内置探针 `all`（两套 libc），其他探针为 `musl`；`--guest` 强制把源文件作为客体 shell 脚本（即使后缀 `.c`）；`--cflag` 可重复并替换默认 C 编译参数；`--input`/`--patch` 语义同上。仓库内 `tests/probes/pipe-atomicity.c` 和 `tests/probes/unix_abstract_bind_regression.c` 按源码路径识别为内置探针，不能与 `--guest` 同用；其他 `.c` 源作为自定义探针在容器内静态交叉编译，`--guest` 或非 `.c` 源作为 shell 脚本运行。证据默认输出到 `/tmp/opencode/full-<arch>-<8位id>/`，当前不支持 `--results-dir`、`--no-import` 或 `--timeout` 选项（内置探针时限由环境变量设置）；`--quiet`、`--verbose` 语义与其他执行命令一致。默认非 JSON 输出按目标给出 `[arch libc]`、类型（`内置探针`/`自定义探针`/`客体脚本（guest）`）、`通过`/`失败`、断言摘要、失败原因或编译错误、`证据目录：` 和 `过程日志：`；内置探针显示专用验收结果，自定义/guest 明确不套用 LTP `TPASS`/`TFAIL`/`TBROK`/`TCONF`/`TWARN` 归属。容器、编译与客体原始输出默认只写证据日志和过程日志。探针细节与校验见[探针说明](parallel-testing.md#定向与分片回归)。
- `scan <arch> [cases]...` / `resume <results.csv>`：`scan` 按架构并行分片，`resume` 从原 `results.csv` 只恢复未启动项；`resume` 用 `--arch`（默认 `all`），并读取同目录原 `manifest.json` 与分片日志。分片选择器可写完整 `ltp:<libc>:<文件名>` 或 `ltp-batch:<libc>:<逗号分隔文件名>`；裸 LTP 文件名配合 `--libc` 展开为 `ltp:<libc>:<文件名>`，默认两套 libc，显式选择器不能同时带 `--libc`。`-j/--jobs` 取 `1..=64`，默认 8；`TEST_BATCH_SIZE` 默认 32（`1..=256`）；`--timeout` 是普通脚本分片时限秒数（默认 `TEST_TIMEOUT` 或 1800），`--ltp-timeout` 是 LTP 批次时限秒数（默认 `TEST_LTP_TIMEOUT` 或 300），命令行参数优先于同名环境变量；`--results-dir` 默认 `/tmp/opencode/starryos-shards`（或 `TEST_RESULTS_DIR`），恢复/重建沿用原结果目录。`scan`/`resume` 要求 `SNAPSHOT=y`、支持 `--input`、`--quiet` 与 `--verbose`（无 `--patch`/`--no-import`，也不读写索引）；`TEST_CPU_AFFINITY=<cpu>` 将分片 VM 绑定到单个逻辑 CPU，要求并发数为 1，并使其 VM 租约与普通分片互斥。缺少原 `manifest.json`、请求位置缺行/来源冲突或旧版 CSV 会拒绝恢复；没有未完成任务时打印自然语言提示并退出 0。默认非 JSON 进度与心跳写 stderr，最终 stdout 摘要给出覆盖/完成/失败/未运行分片数量、失败分片的 arch/selector/状态/日志路径、`证据目录：`、`过程日志：`、`结果清单：` 与下一步，不再整段倾倒 `summary.txt`；构建失败、finish 失败、恢复拒绝也给出自然语言结论和下一步（失败保留原有非零退出码，`summary.txt` 原件与 JSON `summary` 字段不变）。退出码 `0` 对应 `success`；非零时结合 `exit_class` 判读：信号中断为 `cancelled`（退出码 `128+signal`），已启动分片非零/超时/覆盖失配等分片执行失败为 `shard_failure`（退出码 1），构建失败、finish 失败、资源保护/准入中止以及参数/恢复/证据拒绝为 `infrastructure_failure`（退出码保留实际失败码：早期拒绝/构建失败按实际或 1，资源保护/准入中止或单独 finish 失败等路径为 2）；多个原因同时存在时按 `cancelled` > `infrastructure_failure` > `shard_failure` > `test_failure` > `success` 聚合。查询时结合 `results.csv`、日志与 `shards[].status` 判读；分片进程退出状态不代表内部断言全部通过。
- 共用约束：所有执行类命令使用公开盘快照（`scan`/`resume` 和内置探针要求 `SNAPSHOT=y`，`run`/`full`/其他探针强制容器使用快照）；在本轮结束前保持源码不变，同一工作树的独立构建或回归会被拒绝，并行开发使用不同 worktree。`--input` 只纳入未跟踪输入，`--patch` 只在隔离工作树生效；当前不支持自动创建或修改 Git 提交/远端工单。

## 进度、结果目录与索引

**准备慢时**，用 `XTEST_TIMING=1 just xtest run rv --libc both open10` 在 stderr 查看阶段耗时。`run` 和 `full` 正常收尾时会尝试在 Campaign 根目录保存 `timings.json`，恢复执行另存 `timings-<本轮标识>.json`。计时不参与证据判定；中途退出可能没有计时文件。

- `phases` 汇总预检 `preflight`、准备 `prepare`、启动前核对 `pre_launch` 和容器执行 `execute`，`events` 可区分各组。容器执行还包括构建和证据采集，不是纯客体耗时。
- `disk_digest` 是准备和启动前核对中的读盘时间，不要重复相加。`full_hashes`、`cache_hits`、`hashed_bytes` 分别是完整读盘次数、准备阶段复用次数、实际哈希字节数。同轮同架构的两个 libc 可复用初始盘摘要；每次启动前仍独立重算，恢复或新运行重新建立基线。

所有执行命令默认不把构建、容器、QEMU 或其他子进程的原始 stdout/stderr 刷到终端，原始内容保留在证据日志与过程日志中（`run`/`full` 每个 attempt 的 `process.log`，`scan`/`resume` 证据目录的 `process.log`，`probe` 每个目标的 `process.log`）。`run`/`full` 默认在每组实际启动前后向 stderr 输出简洁进度，包含 `[arch libc]`（`full` 为 `[arch full]`）、第几组/总组数、选用例数、执行完成状态/退出码和耗时；`scan`/`resume` 默认在 stderr 输出清单、构建、开始分片、分片完成和收尾进度，最终 stdout 摘要给出覆盖与失败分片详情。`probe` 默认在 stderr 输出目标开始/结束进度、在 stdout 输出每个目标的自然语言摘要。长任务等待（`run`/`full` 子进程、`scan`/`resume` 调度/构建/收尾、`probe` 客体执行）在 stderr 周期性输出带 `已耗时` 和当前阶段/任务信息的自然语言心跳，默认每 30 秒一次；测试或需要缩短间隔时可设置 `XTEST_HEARTBEAT_INTERVAL_SECS`（正数秒，可为小数），该变量只改变心跳频率，不改变超时、取消、资源租约、任务锁或原始日志。`--verbose` 把容器、构建、子进程与客体原始输出实时写到 stderr（同时仍写入过程日志）；`--quiet` 抑制默认进度与心跳，只保留最终结果摘要和失败/错误所需诊断。`--quiet` 与 `--verbose` 可以同时使用，此时省略进度与心跳但仍输出原始过程日志；内部 quiet 调用同样不输出进度与心跳。`--json` 模式下 stdout 只保留一个 JSON 文档，进度、心跳、`证据目录：` 等人类诊断、错误与 `--verbose` 过程日志都写 stderr。`--no-import` 与进度/详细输出互不影响。

`run` 和 `full` 在每个 attempt 完成后立即用原始证据加载并导入索引（不等待整轮结束），成功时在非 JSON 输出中立即打印该 attempt 的 `已导入：` 证据目录、`运行 ID：` 和可直接复制的 `xtest report <运行 ID>` 命令；使用自定义 `--db <路径>` 时自动导入使用该索引，打印的 `report` 命令也带相同的 `--db`（默认索引命令不带）。最终汇总不再重复打印这些已导入信息；`--json` 模式 stdout 不输出这些人类文本，只在最终文档的 `attempts[].import` 与 `report_command` 中反映全部结果。索引默认位于 `${XDG_STATE_HOME:-$HOME/.local/state}/starryos/xtest/`，按 Git 公共目录区分。使用自定义 `--results-dir <DIR>` 时，最终 Campaign/证据路径、摘要和导入索引中的目录都使用该规范化结果根目录，自动导入后的查询命令仍可直接对自定义目录下的运行生效。`--no-import` 显式跳过自动导入，但仍保留原始证据和自然语言摘要，之后可手工 `import`。单个 attempt 自动导入失败（坏 manifest、数据库不可打开或写入失败等）只把该 attempt 标记为 `import.status=failed` 并保留原始证据与错误，后续 attempt 继续执行；最终退出分类仍按基础设施失败处理为 1（优先于测试失败），stderr 给出重新导入提示，测试摘要仍会输出。自动导入成功不改变测试执行退出码（完整执行仍为 0 或 2，不完整仍为 1）。中断、取消或后续 attempt 基础设施失败时，此前已完成 attempt 已各自入库可直接按运行 ID 查询。`--db` 同时用于 `import`、`report`、`history`、`status`、`diff` 和 `contest` 查询；`scan`/`resume`/`probe` 不读写索引。

`"$xtest" import <目录>...` 既接受单个证据目录，也识别 `Campaign:` 根目录并按 attempt 顺序逐个导入其中的合法 attempt，多个目录混合传入时逐个处理；任一目录或 attempt 导入失败都会在 stderr 输出错误并返回非零（导入命令失败返回 3）。`"$xtest" report <单个 attempt 证据目录>` 直接在打开索引前用原件加载并展示，不要求数据库存在也不创建默认或指定的 `--db`；目录无效或缺失时明确报错。`"$xtest" report <Campaign 根目录>` 按 attempt 顺序读取已导入的所有 run，文本摘要与单个 `report` 一致；`report <运行 ID>` 通过索引查询。对运行标识、单个证据目录或 Campaign 根目录的 `--json` 均使用统一信封（见下节），运行标识和单个证据目录的 `data` 为单个 Run 记录（含 `attempts[].outcome`），Campaign 根目录的 `data` 包含 `directory`、`campaign_id`、`plan_id` 和按顺序排列的 `attempts`（每项含 `number`、`path`、`run`）。缺少运行标识、尚未导入或目录不是有效证据/Campaign 根目录时会明确报错；Campaign 尚未导入时的提示会带 `import` 命令。

`run` 和 `full` 启动客体前把执行计划写到 `Campaign:` 根目录：`campaign.json` 保存计划关联，`attempts/<序号>.json` 记录 attempt 顺序，每个 attempt 的原始证据位于对应运行 ID 子目录；`probe` 和 `scan`/`resume` 打印的 `证据目录：` 是单份证据目录。用 `"$xtest" campaign <Campaign 根目录>` 从原件重建请求顺序、首次结果和后续尝试（输出直接 JSON，不读写索引）。保留整个目录，重复文件名按原始序号区分。`scan` 和 `resume` 由宿主 Rust 调度器制定请求计划，容器内复用原有清单读取、内核构建和产物校验；不同工作树的实例在 `/tmp/opencode/starryos-xtest-resources` 协调 VM 内存、任务名额和 LA 转发端口，退出或异常终止后由文件锁释放租约；使用 `TEST_CPU_AFFINITY` 的时序实验与普通 VM 互斥。恢复保留原结果目录的全部日志和清单，只把未启动后缀写入新运行目录；普通脚本按原完成状态续排，LTP 已启动未完成项留在原尝试，缺原件或清单冲突时拒绝恢复。结果目录中的 `manifest.json` 记录源码、容器、构建摘要和请求清单，`results.csv` 记录每个分片的覆盖与恢复来源。`just test-full` 直接调用 `xtest full`，`just test-shards` 直接调用 `xtest scan/resume`，任务锁由 Rust 与最小 `scripts/task-lock.sh` 共同维护；旧 `regression.py`、`test-shards.sh` 和探针包装脚本已移除。`scripts/` 中剩余的 Python/Shell 只承担容器、镜像、QEMU、构建及容器内低层准备。`scan`/`resume` 按 `requests` 逐位置核对所选架构的记录，缺行视为状态未知并停止恢复；缺少请求计划或 `recovery_of` 列的旧证据可用 `import` 查询历史。

## JSON 输出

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

## 索引与历史查询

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
