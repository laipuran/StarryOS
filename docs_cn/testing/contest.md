# 2026年 OS 中西部与华南区域赛——内核实现竞赛

来源：[希冀平台赛题页面](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn)，2026-12-02 核对。

赛题页面直接打开可能为空白；遇到空白时，从 [赛事入口](https://os.educg.net/) 进入比赛后再打开赛题页面。

## 提交说明

本次大赛允许使用 C/C++ 或 Rust 语言开发操作系统内核，使用希冀平台内置 GitLab 提交代码。可以直接使用队伍账号和密码登录 GitLab；其他成员则需要在 <https://course.educg.net/sv2/indexexp/contest/index.jsp> 注册账号。登录 GitLab 后，需要使用队伍账号创建项目，并把队员加入项目成员。项目名称建议：`OSKernel2026-X`，项目描述：队伍 ID、队伍名称、学校名称。

评测时，将仓库链接粘贴到提交框内即可，详见提交页面的帮助。

## GitLab 以及非比赛账号使用 GitLab 说明

1. **队伍账号创建 GitLab 账号流程：**
   - 从官网跳转至比赛平台后，点击右上角修改密码。
   - 密码修改完成后，点击 GitLab 图标，使用队伍账号和上一步中修改的密码登录。
2. **非比赛账号队员 GitLab 账号注册流程：**
   - 在 <https://course.educg.net/sv2/indexexp/contest/index.jsp> 注册账号。
   - 点击顶部导航栏的 GitLab，比赛平台会自动创建一个 GitLab 账号。
   - 后续比赛账号在 GitLab 项目内的成员内，将新注册的账号加入即可。
3. GitLab 项目仓库默认是 private，按照大赛要求，参赛队在每阶段截止前公开项目。
4. 推拉代码使用 https 协议，不支持 ssh 协议。
5. 提交时只需提交仓库地址链接，请勿在链接后添加多余字符。

## 提交注意事项

本次大赛的初赛阶段评测使用 QEMU 虚拟环境。提交的项目根目录中必须包含一个 Makefile 文件。评测时会自动执行 `make all`，项目应在 `all` 目标中编译并生成 ELF 格式的 `kernel-rv` 和 `kernel-la`。如果系统需要辅助文件（如 rootfs），也可生成 `disk.img`，运行 QEMU 时会一同挂载；`disk.img` 是可选的。

QEMU 启动时还会使用 `-drive file` 参数挂载磁盘镜像，磁盘镜像为 EXT4 文件系统，没有分区表。在磁盘镜像的根目录里包含若干预先编译好的 ELF 可执行文件和测试脚本（以下简称测试点），测试脚本命名格式为 `xxxxxx_testcode.sh`。您的操作系统在启动后需要主动扫描磁盘，并依次运行其中每一个测试点，将其运行结果输出到屏幕上，评测系统会根据您操作系统的屏幕输出内容进行评分。

您可以根据操作系统的完成度自由选择跳过其中若干个测试点，未被运行的测试点将不计分。自行运行测试点时，按脚本格式输出测试组开始和结束标记，例如 `#### OS COMP TEST GROUP START basic ####`。

测试点的执行顺序与评分无关，多个测试点只能串行运行，不可同时运行多个测试点。具体测试点的数量、内容以及编译方式将在赛题公布时同步发布。

当您的操作系统执行完所有测试点后，应该主动调用关机命令。评测机会在检测到 QEMU 进程退出或达到最长限制时间后进行打分。

### RISC-V QEMU 启动命令

其中 `os_file` 为您生产的 kernel-rv 文件；`fs` 为包含测试点的磁盘镜像；`disk.img` 为您仓库编译时生成的磁盘镜像文件，若没有生成此文件则运行时命令不包含 `disk.img`。

```sh
qemu-system-riscv64 -machine virt -kernel {os_file} -m {mem} -nographic -smp {smp} -bios default \
  -drive file={fs},if=none,format=raw,id=x0 \
  -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0 -no-reboot \
  -device virtio-net-device,netdev=net -netdev user,id=net \
  -rtc base=utc \
  -drive file=disk.img,if=none,format=raw,id=x1 -device virtio-blk-device,drive=x1,bus=virtio-mmio-bus.1
```

### LoongArch QEMU 启动命令

各部分含义与 RISC-V 相同。

```sh
qemu-system-loongarch64 -kernel {os_file} -m {mem} -nographic -smp {smp} -drive file={fs},if=none,format=raw,id=x0 \
  -device virtio-blk-pci,drive=x0 -no-reboot \
  -device virtio-net-pci,netdev=net0 \
  -netdev user,id=net0,hostfwd=tcp::5555-:5555,hostfwd=udp::5555-:5555 \
  -rtc base=utc \
  -drive file=disk-la.img,if=none,format=raw,id=x1 -device virtio-blk-pci,drive=x1
```

`virtio-blk-pci` 使用 PCI 总线，不指定 `virtio-mmio-bus.0`。赛题原命令中的该 bus 参数在本地 QEMU 10.0.2 上报 `Bus 'virtio-mmio-bus.0' not found`，因此本仓库的运行入口省略它；评测 QEMU 版本仍以赛题方环境为准。

评测环境中的 QEMU 版本：

```text
qemu-system-riscv64 --version
QEMU emulator version 9.2.1
Copyright (c) 2003-2024 Fabrice Bellard and the QEMU Project developers

qemu-system-loongarch64 --version
QEMU emulator version 9.2.1
Copyright (c) 2003-2024 Fabrice Bellard and the QEMU Project developers
```

您的项目中如果要使用第三方库，请以源代码的方式提交并与内核一同编译，不应该直接提交二进制文件。

评测系统在 Clone 您的项目时，会过滤掉目录中所有的隐藏文件和目录。如果您的程序在构建时一定依赖隐藏目录，如 `.cargo`，则提交的项目中可以将该目录修改为其他名字，在 Makefile 中再将其修改为 `.cargo`。

出现提示“评测时间过长”可能的原因有：

1. 未将所需的第三方包放在项目中，导致编译时在线下载依赖的时间过长。
2. 运行结束后没有及时关闭 QEMU。
3. 提交的代码中存在 BUG，导致运行速度过慢。

**对评测机进行任何形式的逆向工程的行为均视为作弊！**

## 评测所使用的环境说明

- Dockerfile 和相关工具链：<https://github.com/zhouzhouyi-hub/os-contest-image/>
- 镜像下载：`docker pull zhouzhouyi/os-contest:20260510`

## 测试用例和说明

- 测试用例下载：<https://github.com/oscomp/testsuits-for-oskernel/blob/pre-2025/>
