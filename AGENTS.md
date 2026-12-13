# 内核竞赛协作约定

## 评测依据

- 查官方得分先读 `docs_cn/testing/contest-results.md` 的评测版本和汇总，再定位对应架构、libc 和样例。只有平台回分才更新此表。
- 本地验证按实际用例结果判断通过，退出码和组结束标记不足以判定。仅当结论、关键证据、覆盖范围或影响解释的环境发生变化时，更新 `docs_cn/testing/local-test-results.md` 的对应条目；标明未验证范围，原始日志留在仓库外。
- `docs_cn/testing/results.md` 只留仍影响开发的问题：结论、关键证据、复现条件、影响、下一步和未验证范围。验证修复后移除对应问题及失效线索。

## 构建与运行

- PR 验证通过 `just container ...` 在项目 Dev Container 内执行；固定镜像缺失时，先取得确认再拉取或构建。
- 测试入口见 `docs_cn/testing/README.md`。执行竞赛 `make all`、`just run`、`just test` 或 `just test-shards` 后，核实产物为加载地址正确的 ELF、运行时由 QEMU 直接加载且未生成裸内核 `.bin`。通用构建与显式 `UIMAGE=y` 路径独立。
- 在其他 worktree 跑公开盘测试时，用 `git worktree list` 找主 worktree；目标盘缺失时硬链接主工作树的 `testdata/sdcard-{rv,la}.img` 对应镜像，已有目标先检查，不覆盖。硬链接盘必须使用 QEMU 快照（`SNAPSHOT=y` / `-snapshot`）；无法硬链接或保证隔离时，先确认替代方案。
- 操作 PR 时显式指定并核实目标仓库，合并前核对 base。
