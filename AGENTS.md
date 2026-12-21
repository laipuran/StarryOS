# 内核竞赛协作约定

- 并行修复使用独立工作树，逐个验收合并。每次合入后重新核对下一项的验证基线。

## 评测依据与记录职责

- 查官方得分先读 `docs_cn/testing/contest-results.md` 的评测版本和汇总，再定位对应架构、libc 和样例。只有平台回分才更新此表。
- `docs_cn/testing/local-test-results.md` 只记录本地集成评测结果。参照 `contest-results.md`，仅用表格列出评测信息、结果汇总和按架构、libc 区分的样例明细。禁止写入定向回归、单项复测、临时实验、诊断与修复过程或逐次运行历史；不得用定向结果补齐或覆盖集成结果。
- 本地验证按实际用例结果区分通过、失败、未运行和未完成，标明未验证范围。退出码和组结束标记不足以判定通过。
- 评估优化收益时读 `docs_cn/testing/contest-analysis.md`，核对评分模型和时间预算适用的评测版本。区分官方规则、实测数据和推算结论。具体问题、复现证据和验收进度只在对应 Issue 跟踪。
- 工单统一在 [laipuran/StarryOS Issues](https://github.com/laipuran/StarryOS/issues) 跟踪。评论只写影响协作者判断或行动的新结论、修复与验证证据、需要协作解除的项目阻塞。个人环境、工具配置、派工和临时执行问题只在对话中处理。`.tickets/` 仅作历史归档。PR 正文汇总本次变更的验证结果及未验证范围。派发诊断、交接任务或保存原始日志时按[回归证据与交接](docs_cn/testing/README.md#回归证据与交接)执行。

## GitHub Issue 状态

用 Assignees 表示负责人，Labels 标注优先级和方向，GitHub 原生 Status 表示整票进度。认领不等于开工，两者仅更新相应字段。阶段变化时同步 Status 并回读确认；阻塞时保留当前阶段。

仅缺官方评测证据时加 `等待回分` 标签，保留当前阶段，在工单写明待核对的版本、样例和解除条件。自主选票跳过该标签；点名工单时先核对回分，未取得可比的新证据不重复调查。新回分满足解除条件后移除标签，再按结果继续或验收；缺测不算解除。

- `Draft`：信息待补。需求已确认但尚未安排时用 `Backlog`；目标和验收条件明确、待实施时用 `Todo`。
- `In progress`：已开始调查、复现或修复。部分修复用 `Refs #编号` 关联 PR。合入后仍有工作时保持工单开放，列出剩余项；暂缓后续工作时加 `Partial Done` 标签并释放自己的认领，原生状态保持 `In progress`。恢复处理或整票验收时移除标签。
- 复杂改动重点审查，实际受阻时按[复杂任务交接](docs_cn/testing/README.md#复杂任务交接)决定是否移交。交接完成后释放自己的认领。尚无部分修复合入时保留当前阶段，不加 `Partial Done`。
- `In review`：整票所需的 PR 已提交，等待审阅、回归或验收。需要继续修复时退回 `In progress`。
- `Done`：整票验收通过。调查票须有足以决定下一步的证据；源码修复还须通过目标及关联用例验证、固定容器检查和所需回归，并合入目标分支。依赖官方回分的工单须等平台结果。仅当合并即可结案时使用 `Closes #编号`。
- `Not planned`：明确不再处理，评论说明理由。`Duplicate`：确认重复，关联原工单。

## 构建与运行

- PR 验证通过 `just container ...` 在项目 Dev Container 内执行；固定镜像缺失时，先取得确认再拉取或构建。
- 测试入口见 `docs_cn/testing/README.md`。执行竞赛 `make all`、`just run`、`just test` 或 `just test-shards` 后，核实产物为加载地址正确的 ELF、运行时由 QEMU 直接加载且未生成裸内核 `.bin`。通用构建与显式 `UIMAGE=y` 路径独立。
- 在其他 worktree 跑公开盘测试时，用 `git worktree list` 找主 worktree；目标盘缺失时硬链接主工作树的 `testdata/sdcard-{rv,la}.img` 对应镜像，已有目标先检查，不覆盖。硬链接盘必须使用 QEMU 快照（`SNAPSHOT=y` / `-snapshot`）；无法硬链接或保证隔离时，先确认替代方案。
- 操作 PR 时显式指定并核实目标仓库，合并前核对 base。
