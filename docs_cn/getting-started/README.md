# 快速入门

推荐使用仓库的 Dev Container。也可在 Linux 上准备 `rust-toolchain.toml` 指定的 Rust 工具链、目标、`rustfmt`、`clippy`、GNU Make 和评测容器中的 QEMU。环境命令见[开发工作流](../development/workflow.md)。

比赛构建使用固定的 `nightly-2025-05-20`，构建入口会为该版本仍需门控的 API 按 crate 开启特性。自定义环境可运行 `just setup` 安装该工具链及 `rustfmt`、`clippy`；开发容器已准备这些组件。

```sh
just doctor
just build
just images rv
just test rv ltp:musl:open10
```

在开发容器的仓库根目录执行以上命令。`just build` 构建 RISC-V 的 `kernel-rv` 和 LoongArch 的 `kernel-la`，比赛入口为 `make all`。Cargo 使用[离线依赖](../development/README.md)。`just images rv` 另需网络，下载并校验 RISC-V 公开盘；已有镜像时先核对来源。最后一步在快照中运行 musl 的 `open10`，检查串口里的用例名和实际断言。

换用 LoongArch 时，把后两条命令中的 `rv` 换为 `la`。进入交互式 BusyBox 使用 `just run rv` 或 `just run la`。需要保存结构化回归证据时，回到宿主机，按 [xtest 使用指南](../testing/xtest-guide.md)准备独立的 stable Rust 环境。
