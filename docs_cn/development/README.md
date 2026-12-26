# 开发维护

- [日常开发工作流](workflow.md)：使用 `just` 管理环境、构建、检查、比赛参数运行与离线评测构建验证。
- [开发者与 AI 如何验证一次修复](verification.md)：从管道短写案例了解任务约定、分片与串行的选择、结构化结果和证据复核。

## 离线依赖

希冀评测会过滤隐藏文件，且依赖下载可能占用评测时间。`make all` 显式读取 `cargo/config.toml`，用 `vendor/` 的源码在 `--locked --offline` 模式下构建。配置生成工具 `axconfig-gen` 按其发布锁文件从同一份源码树编译，平台配置也取自 vendored crate。

用户态 `runner/` 使用独立锁文件。`scripts/build-runner.sh` 从固定工具链的 `rust-src` 构建 Linux musl 标准库，复用容器内交叉编译器静态链接。`scripts/vendor.sh` 同时读取标准库的 `library/Cargo.lock`；更新工具链时也要同步依赖。制盘使用比赛镜像中的 `sfdisk`、`mkfs.vfat` 和 `mcopy`。

修改依赖时，同步更新对应的 `Cargo.lock`，再在能访问 crates.io 的 Linux 环境运行：

```sh
sh scripts/vendor.sh
```

脚本按锁文件生成版本化的依赖目录，保留包校验和，过滤隐藏文件及不参与构建的预编译 Windows 库和测试附件，并将文件清单保存为 `cargo-checksum.json`。`make` 在构建前恢复 Cargo 使用的 `.cargo-checksum.json` 软链接。提交更新时一起提交依赖清单、锁文件和 `vendor/` 变动。

验证方式：用一份过滤了隐藏文件的干净源码，设置空的 `CARGO_HOME`，在禁用网络的容器中运行 `make all`，并用 `file kernel-rv kernel-la` 检查架构。预先安装 `rust-toolchain.toml` 指定的工具链和目标；构建依赖源码与 Rust 工具链是两个独立的准备项。
