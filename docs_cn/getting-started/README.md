# 快速入门

推荐使用仓库的 Dev Container。也可在 Linux 上准备 `rust-toolchain.toml` 指定的 Rust 工具链、目标、`rustfmt`、`clippy`、GNU Make 和评测容器中的 QEMU。环境命令见[开发工作流](../development/workflow.md)。

比赛构建使用固定的 `nightly-2025-05-20`，构建入口会为该版本仍需门控的 API 按 crate 开启特性。自定义环境可运行 `just setup` 安装该工具链及 `rustfmt`、`clippy`；开发容器已准备这些组件。

```sh
just build
```

构建在仓库根目录生成 RISC-V 的 `kernel-rv` 和 LoongArch 的 `kernel-la`。比赛入口仍是 `make all`；`just build` 只是日常开发的快捷入口。使用 `just run rv|la` 可按赛题启动参数进入 BusyBox 交互 shell；使用 `just test rv|la [过滤器 ...]` 运行全量或定向测试。Cargo 从仓库内读取依赖源码；参见[开发工作流](../development/workflow.md)和[离线构建与依赖维护](../development/README.md)。
