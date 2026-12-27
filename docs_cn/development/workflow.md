# 日常开发工作流

## 命令入口

`justfile` 是给开发者使用的命令菜单。自动化直接调用下文的脚本或 Make 目标，和对应 recipe 共用实现。评测机执行 `make all`，生成 ELF 格式的 `kernel-rv`、`kernel-la` 和两张 Runner 辅助盘。

| 命令 | 作用 |
|---|---|
| `just` | 列出可用任务。 |
| `just setup` | 显式联网安装固定 Rust 工具链、双架构 target、rustfmt 和 Clippy。 |
| `just doctor` | 只读检查工具链、target、交叉编译器、QEMU 与构建工具，不自动安装。 |
| `just build` | 编译双架构 release ELF；可用 `just build rv debug` 选择架构和模式。 |
| `just check` | 检查两个 Rust 工作区的格式、vendor、Python 回归工具单元测试、双架构内核 Clippy 和 Runner 构建。 |
| `just check-xtest` | 宿主机使用 stable 和本地 Cargo 缓存离线运行 xtest 测试及全目标 Clippy，警告视为错误。 |
| `just fmt` | 格式化根工作区和独立的 `runner/`。 |
| `just clean` | 清理构建产物，不删除测试盘。 |
| `just vendor` | 按锁文件更新本地依赖源码；需要联网。 |
| `just vendor refresh axtask` | 离线更新指定本地路径依赖的校验清单，可传多个 crate 名。另支持明确指定已有补丁的注册表包 `axallocator` 0.2.0、`axpoll` 0.1.2 和 `bitmap-allocator` 0.2.1，保留原包校验值。 |
| `just vendor check` | 比较实际文件和清单；在宿主机有 Git 元数据时同时检查被忽略的文件。 |
| `just images [rv\|la\|all]` | 下载并校验公开测试盘；默认下载两架构。 |
| `just run rv` | 构建并启动 RV 内核镜像，进入 BusyBox 交互 shell。 |
| `just run la` | 构建并启动 LA ELF，进入 BusyBox 交互 shell。 |
| `just test rv [过滤器 ...]` | 运行 RV 全量测试，或按给定过滤器逐项运行。 |
| `just test la [过滤器 ...]` | 运行 LA 全量测试，或按给定过滤器逐项运行。 |
| `just debug rv\|la` | 使用现有 GDB 启动流程进行底层调试；与比赛运行入口分开。 |

`just --list` 只列常用命令。`just fmt-check`、`just lint` 分别只检查格式和内核 Clippy；`just ci-test rv|la` 检查 BusyBox 提示符，`just udp-recv-contract <架构> <libc>` 运行 [UDP 专项回归](../../tests/README.md)。这四个命令仍可直接调用。

`just run` 直接加载对应模式的 ELF，RV 使用 MMIO 块设备，LA 使用 PCI 块设备。退出 BusyBox shell 后，客体内核进入空闲状态，QEMU 仍保持运行；在终端按 `Ctrl-A`、再按 `X` 退出 QEMU。该命令挂载对应测试盘，不自动运行测试脚本。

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

`run` 和 `test` 会为所选架构重新构建本地 ELF。按[回归故障定位](../testing/diagnostics.md)核对实际加载地址和启动参数。测试盘默认以 `-snapshot` 挂载，写入留在临时层。硬链接到主工作树的公开盘必须使用快照。只有在独立副本上需要保存修改时，才设置 `SNAPSHOT=n`。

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

固定镜像只提供内核工具链。执行 `just container just check` 或 `just container bash scripts/check.sh` 时，宿主机先比较工作树与 `HEAD`、`origin/oskernel-2026` 的共同祖先。`tools/xtest/` 有差异、存在未忽略的新文件或无法确定基线时，自动执行 `just check-xtest`，通过后再启动容器。检查前先更新远端跟踪分支。直接在容器内执行 `just check` 只覆盖容器部分。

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
- `bash scripts/check.sh`：本地综合检查；`--fmt-only` 和 `--lint-only` 分别选择格式和内核 Clippy。
- `bash scripts/container.sh <命令...>`：使用已有开发镜像；`bash scripts/doctor.sh` 在容器内检查环境。
- `scripts/judge-build.sh`：执行隔离、断网的评测构建复核。
- `scripts/fetch-test-images.sh`、`scripts/vendor.sh`、`scripts/prepare-vendor.sh`：分别下载测试盘、更新依赖源码、恢复 Cargo vendor 校验链接。
- `sh scripts/test.sh <架构> [过滤器 ...]`：容器内串行构建和执行测试，完整回归和 UDP 回归共用该入口。
- `just xtest <子命令...>`（或构建后的 `tools/xtest/target/debug/xtest`）：宿主机统一解析、查询、探针、任务锁和调度入口；`just test-full`、`just test-shards` 分别直接调用 `xtest full` 与 `xtest scan/resume`，对应[回归入口](../testing/execution.md#ltp-验证入口)。
- `scripts/full_run.py`、`scripts/test-shards.py --listing/--build/--finish`、`scripts/run_evidence.py` 与 `scripts/task-lock.sh`：仅保留容器/QEMU 和低层准备职责；旧的宿主 `regression.py`、`test-shards.sh`、probe 包装及 `task_lock.py` 已移除。

`just debug rv|la` 保留原来的低层 GDB/QEMU 调试流程；它加载 Make 子系统生成的调试镜像，不替代 `just run` 的本地交互 shell 或 `just test` 的本地测试启动。该命令会构建 debug 镜像、暂停 QEMU，在同一终端启动 GDB 并连接 `:1234`：

```sh
just debug rv
```

LoongArch 使用 `just debug la`。
