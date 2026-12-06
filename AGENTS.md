# GitHub PR 操作

- 本工作副本的 PR 目标仓库是个人 fork `laipuran/StarryOS`，父仓库是 `Starry-OS/StarryOS`。列出、检查、编辑或合并 PR 时始终显式使用 `-R laipuran/StarryOS`，并核实仓库身份；不要依赖 GitHub CLI 自动选择仓库。
- 合并前核实目标仓库的默认分支和 PR 的 base。若 PR 的 base 不是默认分支，先说明改 base 会改变 PR 比较范围，并取得用户确认后再调整。
- 默认使用 GitHub rebase merge。若目标仓库不允许或无法执行 rebase merge，停止并取得用户确认后再改用其他合并策略。
- PR 的格式、lint、构建和测试在项目 Dev Container 内执行，使用 `just container ...`。若固定镜像不存在，先报告并取得确认，再拉取或构建镜像；不要改用宿主机安装工具来绕过。
- 竞赛构建、运行和测试直接使用完成平台加载地址修正的 ELF，确保 QEMU 与分片测试验证 ELF 加载路径且不生成裸内核 `.bin`；执行 `make all`、`just run/test`、`just test-shards` 后核实这一点。通用构建及显式 `UIMAGE=y` 路径保持独立。

## 测试结果维护

- `docs_cn/testing/results.md` 作为当前开发问题清单，记录对后续开发有行动价值的未解决测试发现、证据、复现条件、影响、下一步及仍需验证的范围。
- 每项测试相关任务或阶段性里程碑完成后，依据新取得的验证结果更新 `docs_cn/testing/local-test-results.md` 中受影响测试点的状态、证据和覆盖范围；运行环境或覆盖范围不同时一并注明。未重新验证的项目保留为未验证，不根据退出码或测试组结束推断通过。
- 问题经验证修复后，从 `docs_cn/testing/results.md` 中删除对应失败项及失效的定位线索，使文档始终反映当前待处理状态。
- `docs_cn/testing/contest-results.md` 记录平台评测结果；本地复测更新本地结果文档，不改写平台成绩。

## Worktree 测试盘

- 在非主 worktree 运行需要公开测试盘的测试时，通过 `git worktree list` 确认主 worktree，并复用其 `testdata/sdcard-rv.img` 或 `testdata/sdcard-la.img`；主 worktree 源镜像存在且目标缺失时创建硬链接，目标已存在时先检查再处理，不覆盖现有文件。
- 硬链接与主 worktree 共用同一文件内容；测试必须使用 QEMU 快照模式（`SNAPSHOT=y` / `-snapshot`），不直接写入硬链接测试盘。
- 硬链接因文件系统边界不可用或无法保证快照隔离时，先报告原因，再取得确认后选择其他镜像准备方式。

## Ticket 维护

- 为 `.tickets/` 中的每份跟踪记录分配稳定编号 `T-YYYYMMDD-NNN`，按创建日期和当日序号生成；创建时检查现有编号并选择该日期下一个未使用序号。
- 将编号写入文件名、标题和编号字段；编号分配后保持不变，不复用、不重排，讨论和交接时引用编号。
- `.tickets/` 是本地忽略目录，编号用于本地引用；需要跨成员共享和追踪时，使用团队共享 issue tracker 的编号。

## RV 工单实施流程

- 本工作副本的实施范围为 RISC-V（RV）；LoongArch（LA）由另一位队员负责。按官方 RV 分项和可复核的本地证据安排工单；共享代码确有 RV 修复需要时，限定最小改动并向 LA 负责人说明影响，不接手 LA 独立问题。
- 开始工单前核对官方评测提交与本地结果对应的源码版本。跨版本本地结果作为线索，先在官方评测对应版本复测，再判断为当前缺陷或分数差异。
- 工单实施使用 GPT-6 Luna Fast 的 `xhigh` 变体；开始前确认该变体可用。每次只实施一张工单，使用独立分支并创建对应 PR；在该 PR 完成审阅和验证后，再开始下一张工单。
- 每个 PR 只包含对应工单的必要实现、测试和结果文档更新，并以仓库默认分支为 base。调查确认无需源码改动时，将证据和结论写回工单，不创建空 PR。
