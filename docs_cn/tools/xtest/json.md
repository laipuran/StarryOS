# xtest JSON 输出

[命令参考](reference.md) · [结果判定](design.md#结果判定)

`--json` 是全局选项，可放在子命令之前或之后。`run`、`full`、`prefix`、`scan`、`resume`、`probe` 以及 `report`、`import`、`history`、`status`、`diff`、`contest` 将结果写成一个 JSON 文档。`campaign` 重建覆盖时直接输出自己的 JSON 对象。

```json
{"schema_version": 1, "rules": "<RULES>", "data": {}}
```

上面只展示外层结构。`rules` 标识解析与判定规则的版本；`data` 的内容由命令决定。调用方按字段名读取结果，允许后续版本增加字段。

## 执行结果

**`prefix` 的 `data`**：`mode` 为 `prefix`，`evidence` 指向运行目录，`target` 保存目标观察结果，`errors` 记录执行异常。`exit_code` 和 `exit_class` 只反映本次前序执行和目标判定。参见[竞赛前序](reference.md#竞赛前序)。

**`run` / `full` 的 `data`**：`campaign`（字符串路径）、`campaign_id`、`plan_id`、`mode`（`runner` 或 `full`）、`exit_code`、`exit_class`、`errors` 和按执行顺序排列的 `attempts`。每个 attempt 含 `number`、`run_id`、`path`、`arch`、`libc`（`full` 为 `null`，实际列表见 `libcs`）、`libcs`、`mode`、`complete`、`outcome`（attempt 级：`passing`/`failed`/`incomplete`；启动失败或证据不可解析为 `incomplete`）、`errors`、`log`（实际存在的原始 attempt 日志路径，否则 `null`）、`process_log`、`import`（`status` 为 `imported`/`failed`/`not_imported`，附 `id` 与 `error`）、`report_command`（未导入或导入失败为 `null`）和 `cases`。每个 case 含 `name`、`arch`、`libc`、`ordinal`、`outcome`（用例级枚举：`passing`、`skipped`、`partial_skip`、`failed`、`timeout`、`warning`、`no_assertions`、`cleanup_unknown`、`conflict`、`incomplete`、`not_run`）、`exit`、`timeout`、`cleaned`、`assertions`（`TPASS`/`TFAIL`/`TBROK`/`TCONF`/`TWARN` 计数）、`log`/`start`/`end`（原始日志文件名与起止行）、`failures`（每条含 `kind`、`log`、`line`、原文 `text` 或读取 `error`）和 `errors`。每个 attempt 完成后立即自动导入并在此结构中反映结果，单个 attempt 导入失败时仅该 attempt 为 `import.status=failed` 且后续 attempt 继续执行。使用自定义 `--db` 时 `report_command` 带相同 `--db`；`--no-import` 时 `import.status=not_imported` 且 `report_command` 为 `null`；自动导入失败时对应 attempt 的 `import.status=failed` 并保留错误，最终退出分类按基础设施失败处理。调度/预检等早期失败也输出同一信封，`data` 为 `campaign`/`campaign_id`/`plan_id` 为 `null`、`attempts` 为空、`errors` 含原因、`exit_code` 为 1、`exit_class` 为 `infrastructure_failure`。

**`scan` / `resume` 的 `data`**：`mode`（`scan`/`resume`）、`evidence`、`run_id`、`plan_id`（可 `null`）、`resumed_from`、`source_results_csv`、`exit_code`、`exit_class`、`no_unfinished_shards`、`errors`、按计划顺序排列的 `requests`（每项含 `arch`、`selector`、`log`、`recovery_of`）、按 `results.csv` 实际记录排列的 `shards`（每项含 `arch`、`selector`、`status`、`return_code`、`duration_s`、`log`、`log_path`、`recovery_of`、`ltp_outcomes`、`ltp_errors`、`errors`）以及 `summary`、`summary_path`、`results_csv`、`manifest_path`、`process_log`。没有覆盖记录时不伪造覆盖率，`ltp_outcomes` 为 `null`；`log_path`、`summary_path`、`results_csv`、`manifest_path` 在文件存在时为实际路径，否则为 `null`。没有未完成任务时 `no_unfinished_shards=true`、`run_id=null`、`requests=[]`、`shards=[]` 且退出 0；缺少原件、分母缺行、恢复来源冲突、`SNAPSHOT` 不是 `y` 或旧版 CSV 拒绝恢复时仍输出同形合法 JSON 错误文档并退出非零。

**`probe` 的 `data`**：`mode`（`probe`）、`source`、`guest`、`cflags`、`builtin`（`pipe`/`unix`/`null`）、`exit_code`、`exit_class`、`errors` 和按架构/libc 顺序排列的 `targets`。每个 target 含 `arch`、`libc`、`evidence`、`run_id`、`source`、`cflags`、`guest`、`builtin`、`kind`（`builtin`/`custom`/`guest`）、`exit_code`、`exit_class`、`errors`、原始 `manifest`/`summary`、`status`（含 `complete`、`host_exit`、`guest_status`、`launch_check`、`snapshot`、`qemu_snapshot`、`mode`、`source_conflict`、`artifact_conflicts`）、`compile`（`compile.json` 的 `command`/`exit`/`binary_sha256`/`error`，guest 为 `null`）、`assertions`（内置探针专用验收的 `status` 为 `passed`/`failed`、`kind`、`errors`；自定义/guest 为 `not_applicable`，不套用 LTP 五类断言计数）、`log`、`compile_log` 与 `process_log`。编译失败、客体非零、日志/清单/摘要缺失或内置断言失败都保留目标结果、输出结构化错误并退出非零；某个目标失败时停止后续目标但保留此前已完成的目标。

**退出码与 `exit_class`**：所有执行 JSON 的 `data.exit_code` 与进程退出码一致；顶层 `exit_class` 与 probe `targets[].exit_class` 由内部执行状态直接产生，不按命令模式或数字退出码反推。稳定取值为 `success`、`test_failure`、`shard_failure`、`infrastructure_failure`、`cancelled`：

- `run`/`full`：`exit_code` 为 `0`/`2`/`1`，分别对应 `success`、`test_failure`、`infrastructure_failure`；信号取消分类为 `cancelled`，保留进程退出码 `1`。
- `scan`/`resume`：`0` → `success`；信号取消 → `cancelled`（`128+signal`）；已启动分片非零/超时/覆盖失配等导致 dispatch 失败 → `shard_failure`（退出码 1）；构建失败、finish 失败、资源保护/准入中止、恢复/参数/证据拒绝 → `infrastructure_failure`（保留实际失败码）。
- `probe`：成功 → `success`；信号取消 → `cancelled`（`128+signal`）；编译失败、证据缺失/畸形、基础设施失败或内置检查无法完成（如缺少日志或 launch 证据不符）→ `infrastructure_failure`；客体退出非零、自定义断言失败或内置专用断言失败 → `test_failure`（非零退出码保持真实失败值，通常为 1）。多目标整体取最合适的失败分类，target 各自保留自己的 `exit_class`，进程退出码与顶层结果一致。
- 同一结果存在多个原因时按 `cancelled` > `infrastructure_failure` > `shard_failure` > `test_failure` > `success` 聚合。失败/取消/恢复拒绝/探针失败的早期文档也保留同形合法 JSON 及一致的 `exit_class`。

## 输出流与参数错误

`--json` 模式下，标准输出只包含结果文档。进度、心跳和错误信息写入标准错误。子进程原始输出默认保存在日志中，使用 `--verbose` 时也实时写入标准错误。

预检失败、证据解析失败、自动导入失败、分片恢复被拒绝和探针编译或断言失败时，调用方仍需同时读取 JSON 和进程退出码。调度前的命令行参数解析错误会在标准错误中给出诊断并退出 2，此时可能没有 JSON。

## 使用 jq 读取结果

在 Bash 管道中启用 `set -o pipefail` 或检查 `${PIPESTATUS[0]}`，保留 xtest 的退出码。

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
