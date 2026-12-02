# 快速入门

在 Linux 上准备 `rust-toolchain.toml` 指定的 Rust 工具链、目标和 `llvm-tools`，并准备 GNU Make、`rust-objcopy` 及评测容器中的交叉编译工具。QEMU 只在启动测试时需要。

比赛构建使用官方镜像预装的 `nightly-2025-05-20`，构建入口会为该版本仍需门控的 API 按 crate 开启特性。其他裸机目标和 `rustfmt`、`clippy` 可按开发需要另外安装。

```sh
make all
```

构建在仓库根目录生成 RISC-V 的 `kernel-rv` 和 LoongArch 的 `kernel-la`。裸 `make` 使用同一入口。已有工具链时，Cargo 从仓库内读取依赖源码；参见[离线构建与依赖维护](../development/README.md)。
