# xtest 命令参考

[使用指南](README.md) · [设计与实现](design.md) · [JSON 输出](json.md) · [索引与历史查询](#索引与历史查询)

以下命令在仓库根目录执行。尖括号表示待替换参数。使用 `"$xtest"` 的命令需要先构建并设置变量，也可以直接使用 `just xtest`。

```sh
cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline
xtest=tools/xtest/target/debug/xtest
```

## 退出状态

`complete` 表示执行覆盖完整。检查用例是否严格通过时，另需查看[断言和运行状态](design.md#结果判定)。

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
- 验证的是**归档时的记录**及保留的原件，不会重读当前公开盘或检查此刻的 ELF。需要验证现存文件时按[回归故障定位](../../testing/diagnostics.md)操作。`contest verify` 是竞赛清单准入检查，两者不能替代。
- `replay` 只接受单个 `run` 的 Runner 证据目录。核对原请求后，在**当前工作树**按原架构、libc、用例顺序（含重复项）新建一次运行。当前树有未跟踪的构建输入时逐个传 `--input <相对路径>`。它不执行归档命令、脚本或补丁，也不恢复旧资源配置；需要同条件对照时另核对版本、补丁、盘、内存和核数。要续跑原 Campaign 未启动的部分，使用 `run --recover`。
- 用 `diff` 对照两个 Git 版本的可比观测；相同版本的不同补丁按各自证据目录核验。

## 命令与参数

执行测试时使用公开盘快照。`scan`、`resume` 和内置探针要求 `SNAPSHOT=y`，`run`、`full` 和其他探针强制容器使用快照。一次执行结束前保持源码不变。同一工作树上的独立构建和测试互斥。

### 定向与完整回归

`run <arch> <case>...` 接受 `rv`、`la` 或 `all`。`--libc` 可选 `musl`、`glibc` 或 `all`（默认，别名 `both`）。每个组合启动独立客体，按请求顺序运行，保留重复文件名。每项在独立临时目录中链接原盘文件并启动 Runner。

启动前，`run` 在已应用补丁和输入的容器环境中通过 `scripts/full_run.py --plan <arch>` 读取公开盘清单。缺少文件时列出全部缺失名称和组合，退出 1，不启动 QEMU，也不生成 Campaign 执行证据。清单读取失败或 JSON 无效同样属于基础设施错误。其他入口不做这项文件名预检。

恢复时向原命令追加 `--recover <Campaign 根目录>`，保持源码、参数、补丁与文件顺序一致。只执行未启动的位置，保留原有失败和未完成记录。恢复后的子序列只能证明本次实际执行的顺序。

`full <arch>` 执行无过滤流程，每个架构运行两套 libc。它不接受用例名、`--libc` 或 `--recover`。完整负载中断后需重新执行。

### 构建输入与运行参数

`run` 和 `full` 共用以下选项：

| 选项 | 行为 |
| --- | --- |
| `--results-dir <目录>` | 创建并规范化结果根目录，在其中创建 `campaign-<id>`。默认根目录为 `/tmp/opencode`。路径无效时在启动或导入前退出 1。 |
| `--timeout <秒>` | 覆盖 `FULL_TIMEOUT`，包括容器内构建与客体运行，默认 86400 秒。 |
| `--input <相对路径>` | 可重复，将未跟踪的构建输入纳入快照和 `combined.patch`。 |
| `--patch <补丁>` | 可重复，在仓库旁的分离工作树中依次应用当前差异、指定输入和补丁。冲突即停，保留工作树与证据。`inputs.json` 记录补丁顺序、来源和 SHA-256。 |

资源参数包括 `MEM`、`SMP` 和 `HOSTFWD_PORT`。输出与索引选项见下文，自动化调用见 [JSON 输出](json.md)。

### 竞赛前序

`prefix <arch> --libc <libc> --stop-after <文件名>` 按竞赛顺序执行到清单内指定的文件名。指定 `rv` 或 `la`；默认 `musl`，选 `glibc` 先跑完整 musl。保留竞赛清单、快照和原生用例期限，`--timeout` 限制整次构建与运行。

远程执行时订阅 stderr 的 `^XTEST_TARGET `（不要把 stderr 全部重定向到文件）。匹配目标状态后先写 `target.json` 并通知，再限时清理本次任务；通知表示拿到状态，不表示通过。`--results-dir` 下独立的 `prefix-*` 目录保留 `serial.log`、`timeline.log` 和最终 `status.json`。退出 0 表示目标严格通过，2 表示目标未通过，1 表示执行异常或取消。前序其他项可能失败；不导入索引，不替代整组回归。

### 探针

`probe <arch> <source>` 接受 `rv`、`la` 或 `all`。Unix 内置探针默认运行两套 libc，其他探针默认运行 musl。`--input` 和 `--patch` 规则同上。

- 内置探针按路径识别 `tests/probes/pipe-atomicity.c` 和 `tests/probes/unix_abstract_bind_regression.c`，使用专用断言判定，不能与 `--guest` 同用。
- 其他 `.c` 文件在容器内静态交叉编译。重复指定 `--cflag` 可替换默认 C 编译参数。
- 非 `.c` 文件或带 `--guest` 的自定义输入作为 shell 脚本放入私有辅助盘。客体在选定 libc 目录执行 `/bin/sh`，`$1` 是该目录的绝对路径。脚本成功时应返回 0。

默认摘要按架构和 libc 列出类型、结果、失败原因、证据与过程日志位置。自定义探针和脚本不套用 LTP 断言规则。原始编译与客体输出保存在 `/tmp/opencode/full-<arch>-<8位id>/`。支持 `--quiet` 和 `--verbose`，不支持 `--results-dir`、`--no-import` 或 `--timeout`。内置探针时限由环境变量设置。详见[探针与分片](../../testing/parallel-testing.md#定向与分片回归)。

### 分片参数

`scan <arch> [cases]...` 按架构分片。`resume <results.csv>` 从同目录的 `manifest.json` 和日志恢复未启动项，通过 `--arch` 选择架构，默认 `all`。缺少清单、请求记录缺行、来源冲突或 CSV 版本过旧时拒绝恢复。没有剩余任务时退出 0。

| 参数 | 取值 |
| --- | --- |
| 选择器 | `ltp:<libc>:<文件名>` 或 `ltp-batch:<libc>:<逗号分隔文件名>`。裸文件名配合 `--libc` 展开，默认两套 libc。显式选择器与 `--libc` 互斥。 |
| `-j`、`--jobs` | 并发数 1 至 64，默认 8。`TEST_BATCH_SIZE` 为 1 至 256，默认 32。 |
| `--timeout`、`--ltp-timeout` | 普通脚本和 LTP 批次的时限，单位为秒。命令行优先于 `TEST_TIMEOUT` 和 `TEST_LTP_TIMEOUT`，默认分别为 1800 和 300。 |
| `--results-dir` | 使用 `TEST_RESULTS_DIR` 或默认 `/tmp/opencode/starryos-shards`。恢复和重建需要保留原目录。 |
| `TEST_CPU_AFFINITY=<cpu>` | 将虚拟机绑定到指定逻辑 CPU，要求并发数为 1，与普通分片互斥。 |

支持 `--input`、`--quiet` 和 `--verbose`，不支持 `--patch`、`--no-import`，不读写索引。进度与心跳写入标准错误，文本摘要给出覆盖、失败分片、证据目录和结果清单。核对 `results.csv`、日志和 `shards[].status` 后再判读程序内部断言。

多种异常并存时，按下表从上到下选取 `exit_class`：

| 分类 | 含义 |
| --- | --- |
| `cancelled` | 信号中断，退出码为 `128 + signal` |
| `infrastructure_failure` | 构建、收尾、资源保护、参数或证据问题。保留实际失败码，早期拒绝通常为 1，资源不足或单独收尾失败等路径为 2。 |
| `shard_failure` | 已启动分片非零退出、超时或覆盖失配，退出码为 1 |
| `test_failure` | 测试失败 |
| `success` | 退出码为 0 |

## 进度、结果目录与索引

**准备慢时**，用 `XTEST_TIMING=1 just xtest run rv --libc both open10` 在 stderr 查看阶段耗时。`run` 和 `full` 正常收尾时会尝试在 Campaign 根目录保存 `timings.json`，恢复执行另存 `timings-<本轮标识>.json`。计时不参与证据判定；中途退出可能没有计时文件。

- `phases` 汇总预检 `preflight`、准备 `prepare`、启动前核对 `pre_launch` 和容器执行 `execute`，`events` 可区分各组。容器执行还包括构建和证据采集，不是纯客体耗时。
- `disk_digest` 是准备和启动前核对中的读盘时间，不要重复相加。`full_hashes`、`cache_hits`、`hashed_bytes` 分别是完整读盘次数、准备阶段复用次数、实际哈希字节数。同轮同架构的两个 libc 可复用初始盘摘要；每次启动前仍独立重算，恢复或新运行重新建立基线。

所有执行命令默认不把构建、容器、QEMU 或其他子进程的原始 stdout/stderr 刷到终端，原始内容保留在证据日志与过程日志中（`run`/`full` 每个 attempt 的 `process.log`，`scan`/`resume` 证据目录的 `process.log`，`probe` 每个目标的 `process.log`）。`run`/`full` 默认在每组实际启动前后向 stderr 输出简洁进度，包含 `[arch libc]`（`full` 为 `[arch full]`）、第几组/总组数、选用例数、执行完成状态/退出码和耗时；`scan`/`resume` 默认在 stderr 输出清单、构建、开始分片、分片完成和收尾进度，最终 stdout 摘要给出覆盖与失败分片详情。`probe` 默认在 stderr 输出目标开始/结束进度、在 stdout 输出每个目标的自然语言摘要。长任务等待（`run`/`full` 子进程、`scan`/`resume` 调度/构建/收尾、`probe` 客体执行）在 stderr 周期性输出带 `已耗时` 和当前阶段/任务信息的自然语言心跳，默认每 30 秒一次；测试或需要缩短间隔时可设置 `XTEST_HEARTBEAT_INTERVAL_SECS`（正数秒，可为小数），该变量只改变心跳频率，不改变超时、取消、资源租约、任务锁或原始日志。`--verbose` 把容器、构建、子进程与客体原始输出实时写到 stderr（同时仍写入过程日志）；`--quiet` 抑制默认进度与心跳，只保留最终结果摘要和失败/错误所需诊断。`--quiet` 与 `--verbose` 可以同时使用，此时省略进度与心跳但仍输出原始过程日志；内部 quiet 调用同样不输出进度与心跳。`--json` 模式下 stdout 只保留一个 JSON 文档，进度、心跳、`证据目录：` 等人类诊断、错误与 `--verbose` 过程日志都写 stderr。`--no-import` 与进度/详细输出互不影响。

`run` 和 `full` 在每个 attempt 完成后立即用原始证据加载并导入索引（不等待整轮结束），成功时在非 JSON 输出中立即打印该 attempt 的 `已导入：` 证据目录、`运行 ID：` 和可直接复制的 `xtest report <运行 ID>` 命令；使用自定义 `--db <路径>` 时自动导入使用该索引，打印的 `report` 命令也带相同的 `--db`（默认索引命令不带）。最终汇总不再重复打印这些已导入信息；`--json` 模式 stdout 不输出这些人类文本，只在最终文档的 `attempts[].import` 与 `report_command` 中反映全部结果。索引默认位于 `${XDG_STATE_HOME:-$HOME/.local/state}/starryos/xtest/`，按 Git 公共目录区分。使用自定义 `--results-dir <DIR>` 时，最终 Campaign/证据路径、摘要和导入索引中的目录都使用该规范化结果根目录，自动导入后的查询命令仍可直接对自定义目录下的运行生效。`--no-import` 显式跳过自动导入，但仍保留原始证据和自然语言摘要，之后可手工 `import`。单个 attempt 自动导入失败（坏 manifest、数据库不可打开或写入失败等）只把该 attempt 标记为 `import.status=failed` 并保留原始证据与错误，后续 attempt 继续执行；最终退出分类仍按基础设施失败处理为 1（优先于测试失败），stderr 给出重新导入提示，测试摘要仍会输出。自动导入成功不改变测试执行退出码（完整执行仍为 0 或 2，不完整仍为 1）。中断、取消或后续 attempt 基础设施失败时，此前已完成 attempt 已各自入库可直接按运行 ID 查询。`--db` 同时用于 `import`、`report`、`history`、`status`、`diff` 和 `contest` 查询；`scan`/`resume`/`probe` 不读写索引。

`"$xtest" import <目录>...` 既接受单个证据目录，也识别 `Campaign:` 根目录并按 attempt 顺序逐个导入其中的合法 attempt，多个目录混合传入时逐个处理；任一目录或 attempt 导入失败都会在 stderr 输出错误并返回非零（导入命令失败返回 3）。`"$xtest" report <单个 attempt 证据目录>` 直接在打开索引前用原件加载并展示，不要求数据库存在也不创建默认或指定的 `--db`；目录无效或缺失时明确报错。`"$xtest" report <Campaign 根目录>` 按 attempt 顺序读取已导入的所有 run，文本摘要与单个 `report` 一致；`report <运行 ID>` 通过索引查询。对运行标识、单个证据目录或 Campaign 根目录的 `--json` 均使用统一信封（见下节），运行标识和单个证据目录的 `data` 为单个 Run 记录（含 `attempts[].outcome`），Campaign 根目录的 `data` 包含 `directory`、`campaign_id`、`plan_id` 和按顺序排列的 `attempts`（每项含 `number`、`path`、`run`）。缺少运行标识、尚未导入或目录不是有效证据/Campaign 根目录时会明确报错；Campaign 尚未导入时的提示会带 `import` 命令。

### 运行目录

`run` 和 `full` 启动客体前把执行计划写到 `Campaign:` 根目录：`campaign.json` 保存计划关联，`attempts/<序号>.json` 记录 attempt 顺序，每个 attempt 的原始证据位于对应运行 ID 子目录；`probe` 和 `scan`/`resume` 打印的 `证据目录：` 是单份证据目录。用 `"$xtest" campaign <Campaign 根目录>` 从原件重建请求顺序、首次结果和后续尝试（输出直接 JSON，不读写索引）。保留整个目录，重复文件名按原始序号区分。

### 分片恢复

`scan` 和 `resume` 由宿主 Rust 调度器制定请求计划，容器内复用原有清单读取、内核构建和产物校验；不同工作树的实例在 `/tmp/opencode/starryos-xtest-resources` 协调 VM 内存、任务名额和 LA 转发端口，退出或异常终止后由文件锁释放租约；使用 `TEST_CPU_AFFINITY` 的时序实验与普通 VM 互斥。恢复保留原结果目录的全部日志和清单，只把未启动后缀写入新运行目录；普通脚本按原完成状态续排，LTP 已启动未完成项留在原尝试，缺原件或清单冲突时拒绝恢复。结果目录中的 `manifest.json` 记录源码、容器、构建摘要和请求清单，`results.csv` 记录每个分片的覆盖与恢复来源。`just test-full` 直接调用 `xtest full`，`just test-shards` 直接调用 `xtest scan/resume`，任务锁由 Rust 与最小 `scripts/task-lock.sh` 共同维护。`scan`/`resume` 按 `requests` 逐位置核对所选架构的记录，缺行视为状态未知并停止恢复；缺少请求计划或 `recovery_of` 列的旧证据可用 `import` 查询历史。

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

## 竞赛清单计划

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

## 工具自身测试

在宿主机运行 `just check-xtest` 检查工具测试和 Clippy。仅运行测试时使用 `cargo +stable test --manifest-path tools/xtest/Cargo.toml --locked --offline`。

测试夹具通过 `XTEST_RESOURCE_DIR` 使用独立临时目录，避免与实际运行争用虚拟机名额和端口。正常执行使用 `/tmp/opencode/starryos-xtest-resources` 协调资源。

这些测试覆盖命令行、帮助、JSON、调度和索引逻辑。验证内核与 [Runner](../ltp-runner.md) 的配合还需要在固定容器和 QEMU 中运行[公开盘测试](../../testing/execution.md)。
