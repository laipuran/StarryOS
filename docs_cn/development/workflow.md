# 日常开发工作流

## 命令入口

日常命令由仓库根目录的 `justfile` 提供；编译始终委托给根目录 `Makefile`。评测机使用的契约保持为 `make all`，生成 ELF 格式的 `kernel-rv` 和 `kernel-la`。

| 命令 | 作用 |
|---|---|
| `just` | 列出可用任务。 |
| `just setup` | 显式联网安装固定 Rust 工具链、双架构 target、rustfmt 和 Clippy。 |
| `just doctor` | 只读检查工具链、target、交叉编译器、QEMU 与构建工具，不自动安装。 |
| `just build` | 编译双架构 release ELF；可用 `just build rv debug` 选择架构和模式。 |
| `just check` | 运行格式检查和双架构 Clippy；不启动 QEMU。 |
| `just fmt` / `just fmt-check` | 格式化或只检查格式。 |
| `just lint` | 只运行双架构 Clippy。 |
| `just clean` | 清理构建产物，不删除测试盘。 |
| `just vendor` | 按锁文件更新本地依赖源码；需要联网。 |
| `just images [rv\|la\|all]` | 下载并校验公开测试盘；默认下载两架构。 |
| `just run rv` | 构建并启动 RV 内核镜像，进入 BusyBox 交互 shell。 |
| `just run la` | 构建并启动 LA 本地平坦镜像，进入 BusyBox 交互 shell。 |
| `just test rv [过滤器 ...]` | 运行 RV 全量测试，或按给定过滤器逐项运行。 |
| `just test la [过滤器 ...]` | 运行 LA 全量测试，或按给定过滤器逐项运行。 |
| `just debug rv\|la` | 使用现有 GDB 启动流程进行底层调试；与比赛运行入口分开。 |
| `just ci-test rv\|la` | 运行 BusyBox shell 冒烟检查；需要对应架构的 `testdata/sdcard-*.img`，用 `just images rv\|la` 准备。 |

`just run` 用来启动系统并交互使用。RV 本地运行直接加载对应模式的 ELF，与 `make all` 生成的评测 ELF 使用相同的 QEMU 物理装载布局；RV 使用 MMIO 块设备。LA 本地运行仍使用平坦镜像并使用 PCI 块设备。退出 BusyBox shell 后，客体内核进入空闲状态，QEMU 仍保持运行；在终端按 `Ctrl-A`、再按 `X` 退出 QEMU。该命令挂载对应测试盘，不自动运行测试脚本。

```sh
just run rv
```

`just test` 用于执行测试盘中的测例。不传过滤器会运行完整测试流程；每个过滤器对应一个脚本名或 LTP 用例名。可一次传入多个过滤器，命令会逐个构建并启动 QEMU，继续运行后续项并返回首个失败状态：

```sh
just test rv
just test rv ltp:open10
just test rv ltp:open10 ltp:openat01 basic_testcode.sh
just test la ltp:musl:open10 ltp:glibc:open10
```

`run` 和 `test` 都会为所选架构重新构建本地启动镜像，并使用相同的 QEMU 设备参数。RV 的评测与本地构建都显式选择 MMIO 总线驱动以匹配 QEMU 的 VirtIO MMIO 设备；本地 RV run/test 将各自的 ELF 直接交给 QEMU。LA 保持其 PCI 启动路径。测试盘默认以 `-snapshot` 挂载，写入留在临时层。只有明确需要保存交互操作或测试对测试盘的修改时，才设置 `SNAPSHOT=n`，例如 `SNAPSHOT=n just run rv`。

QEMU 参数可通过环境变量调整：

```sh
MEM=2G SMP=2 just run rv
QEMU_ARGS='-d guest_errors' just test la ltp:open10
```

## 开发环境

### VS Code Dev Containers

在仓库根目录执行 **Dev Containers: Reopen in Container**。容器基于固定 digest 的比赛镜像构建，保留镜像中的编译器与 QEMU，并安装 `just` 和当前 Rust 工具链所需的开发组件。容器启动后运行 `just doctor`。

镜像构建和开发容器使用 Docker host 网络，以兼容无法创建 bridge veth 接口的 Linux 环境，并支持容器内的依赖、测试盘下载和 QEMU 网络。容器与宿主机共享网络命名空间，容器进程可占用宿主机端口；仅在信任仓库内容和镜像来源时使用。

开发镜像安装 `sudo` 和 `u-boot-tools`（提供 `mkimage`），因此 `make UIMAGE=y` 可在容器内构建。容器默认以普通用户运行，不授予免密 sudo、`NET_ADMIN`，也不映射 TUN/VFIO 设备；已验证的网络后端为 QEMU `user`。`NET_DEV=tap|bridge` 和 `VFIO_PCI=...` 依赖宿主桥接、TAP 脚本、设备及权限；使用前先确认这些资源并明确授权容器权限范围。TAP 目标当前引用 `make/scripts/net/qemu-ifup.sh`，该脚本需在仓库中提供。

### 宿主机命令行管理容器

宿主机需安装 Docker 和 `just`：

```sh
just image-pull
just image-build
just container
just container just check
just judge-build
```

`just container` 使用已构建的 `starryos-dev:20260510`，不会自动拉取镜像。`just judge-build` 则在原始固定比赛镜像中断网构建，过滤隐藏文件、测试盘和构建缓存，并在容器临时目录检查两个 ELF 的架构；它不覆盖工作区产物。

### 自定义环境

在自定义 Linux 环境中需另外准备 `riscv64-linux-musl-cc`、`loongarch64-linux-musl-cc` 和对应 QEMU，再显式运行：

```sh
just setup
just doctor
```

`just setup` 需要网络。普通 `just build`、`just check` 和 `make all` 不会自动安装工具，构建仍通过仓库内 `vendor/` 离线读取 Cargo 依赖。

## 版本与验证边界

- `rust-toolchain.toml` 固定 `nightly-2025-05-20`；不要直接采用其他项目的工具链版本。
- 本地公开测试盘来自 `testsuits-for-oskernel` 的 `pre-20250615` 发布，适用于回归，不代表线上评测盘的精确测试集合。
- Dev Container 使用的 QEMU 版本由固定比赛镜像提供；`20260510` 镜像内为 QEMU 10.0.2。赛题文档列出的评测版本为 QEMU 9.2.1；运行结果应记录实际 `qemu-system-* --version`，不能因参数相同就宣称运行环境完全一致。
- LoongArch 的块设备是 PCI 设备，运行参数省略赛题原命令中无效的 `virtio-mmio-bus.0` 覆盖；该修正及验证依据见[赛题启动参数](../testing/contest.md#loongarch-qemu-启动命令)。
- `just run` 的交互 shell 用于本地系统操作；`just test` 的退出状态和串口输出用于本地诊断，不等于赛题评分结果。

## 脚本职责

- `scripts/run-contest.sh`：集中维护两架构本地启动镜像的 QEMU 参数，并支持本地快照、可选附加盘和额外 QEMU 参数。
- `scripts/check.sh`：生成架构配置并对两个裸机 target 运行 Clippy。
- `scripts/judge-build.sh`：执行隔离、断网的评测构建复核。
- `scripts/fetch-test-images.sh`、`scripts/vendor.sh`、`scripts/prepare-vendor.sh`：分别下载测试盘、更新依赖源码、恢复 Cargo vendor 校验链接。
- `scripts/test.sh`：旧入口的简化转发，接受 `rv|la [过滤器 ...]` 并调用 `just test`；旧的数字分步菜单已退役。

`just debug rv|la` 保留原来的低层 GDB/QEMU 调试流程；它加载 Make 子系统生成的调试镜像，不替代 `just run` 的本地交互 shell 或 `just test` 的本地测试启动。该命令会构建 debug 镜像、暂停 QEMU，在同一终端启动 GDB 并连接 `:1234`：

```sh
just debug rv
```

LoongArch 使用 `just debug la`。
