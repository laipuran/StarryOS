# GitHub PR 操作

- 本工作副本的 PR 目标仓库是个人 fork `laipuran/StarryOS`，父仓库是 `Starry-OS/StarryOS`。列出、检查、编辑或合并 PR 时始终显式使用 `-R laipuran/StarryOS`，并核实仓库身份；不要依赖 GitHub CLI 自动选择仓库。
- 合并前核实目标仓库的默认分支和 PR 的 base。若 PR 的 base 不是默认分支，先说明改 base 会改变 PR 比较范围，并取得用户确认后再调整。
- 默认使用 GitHub rebase merge。若目标仓库不允许或无法执行 rebase merge，停止并取得用户确认后再改用其他合并策略。
- PR 的格式、lint、构建和测试在项目 Dev Container 内执行，使用 `just container ...`。若固定镜像不存在，先报告并取得确认，再拉取或构建镜像；不要改用宿主机安装工具来绕过。
- 竞赛构建、运行和测试直接使用完成平台加载地址修正的 ELF，确保 QEMU 与分片测试验证 ELF 加载路径且不生成裸内核 `.bin`；执行 `make all`、`just run/test`、`just test-shards` 后核实这一点。通用构建及显式 `UIMAGE=y` 路径保持独立。

## 测试结果维护

- `testing results` 作为当前开发问题清单，记录对后续开发有行动价值的未解决测试发现、证据、复现条件、影响、下一步及仍需验证的范围。
- 问题经验证修复后，从 `testing results` 中删除对应失败项及失效的定位线索，使文档始终反映当前待处理状态。
