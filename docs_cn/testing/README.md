# 测试与评测

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。

在仓库根目录用 `curl`、`xz` 和 `sha256sum` 准备测试盘：

```sh
sh scripts/fetch-test-images.sh       # 下载两架构；也可显式选 rv 或 la
```

脚本使用赛题链接所指仓库的 [pre-20250615 公开发布](https://github.com/oscomp/testsuits-for-oskernel/releases/tag/pre-20250615)，校验压缩文件后在 `testdata/` 解包。两张盘的逻辑大小各 4 GiB，Git 忽略 `.img` 文件。公开盘适合本地回归；线上评测使用平台自己的镜像。

运行前先准备对应架构的测试盘。`just run` 启动本地内核镜像并进入 BusyBox 交互 shell；`just test` 启动同一镜像并执行测试盘中的用例。RV 使用 flat binary 和 VirtIO MMIO 驱动，以匹配 QEMU 装载地址与设备总线；`make all` 仍生成评测所需 ELF：

```sh
just run rv
just run la
just test rv
just test la
```

给 `just test` 传入一个或多个过滤器，可定向或批量回归。每个过滤器会单独构建并启动 QEMU：

```sh
just test rv ltp:open10
just test rv ltp:open10 ltp:openat01 basic_testcode.sh
just test la ltp:musl:open10 ltp:glibc:open10
```

本地运行和测试默认添加 `-snapshot` 保护测试盘，退出后丢弃写入。只有明确需要保留交互操作或测试产生的磁盘修改时才设置 `SNAPSHOT=n`，例如 `SNAPSHOT=n just run rv`。公开的 `pre-20250615` 测试盘用于本地回归，不等同于线上评测镜像；测试进度和输出以 QEMU 串口为准，平台评分以线上结果为准。
