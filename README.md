# StarryOS · 又是内核

武汉大学 · 2026 年全国大学生计算机系统能力大赛 · 操作系统设计赛中西部与华南区域赛 · OS 内核实现

[设计与分析报告](docs_cn/design.md) · [快速入门](docs_cn/getting-started/README.md) · [官方评测记录](docs_cn/testing/contest-results.md) · [文档目录](docs_cn/README.md) · [English](README.en.md)

[作品演示视频（百度网盘）](https://pan.baidu.com/s/1gyRybmSGFEwi21qVWFgqkg?pwd=f8fq) · 提取码：`f8fq`

我们在 [StarryOS](https://github.com/Starry-OS/StarryOS) 的 Rust 宏内核上开发，用同一份源码支持 RISC-V 64 和 LoongArch64，在两个架构上分别运行 musl 和 glibc 用户程序。

## 项目组成

| 模块 | 主要工作 |
| --- | --- |
| [内核架构](docs_cn/architecture/README.md) | 双架构启动、Linux 系统调用、任务调度和内存管理 |
| [文件系统](docs_cn/architecture/filesystems.md)与[进程间通信](docs_cn/architecture/ipc.md) | ext4 页缓存复用、描述符就绪检查、管道原子写和信号量等待 |
| [网络](docs_cn/architecture/network.md) | TCP 和 UDP 回环传输中的页帧共享与写保护 |
| [开发与验证工具](docs_cn/tools/README.md) | 宿主机 xtest 调度回归、解析断言，客体 LTP Runner 限制用例运行时间并清理进程 |

## 构建和运行

在仓库根目录用 VS Code 打开 [Dev Container](.devcontainer/devcontainer.json)，或按[开发环境说明](docs_cn/development/workflow.md#开发环境)准备开发镜像。以下命令在开发容器中执行：

```sh
just doctor
make all
just images rv
just test rv ltp:musl:open10
```

比赛入口 `make all` 从仓库内的依赖源码构建 `kernel-rv`、`kernel-la` 和执行器辅助盘。两个内核都是 QEMU 直接加载的 ELF。`just images rv` 需要联网下载公开盘；最后一条只运行一个用例。LoongArch 对应的架构参数为 `la`。

## 回归与评测

开发者和 AI 编程助手在宿主机通过 `just xtest` 使用相同的测试入口。文本摘要和 JSON 输出都能定位到原始日志。比较补丁时，先核对实际构建的源码和测试环境，再检查每个用例的断言与未执行项。详见[回归验证](docs_cn/development/verification.md)。

比赛平台独立构建并运行内核。查看[官方回分](docs_cn/testing/contest-results.md)、[评分分析](docs_cn/testing/contest-analysis.md)和[本地集成结果](docs_cn/testing/local-test-results.md)时，请核对各自的源码版本和运行条件。

## 来源与许可

StarryOS 源码沿用 [Apache-2.0](LICENSE)，原始贡献者见 [NOTICE](NOTICE)。第三方组件保留各自许可；本队原创的中文竞赛文档采用 [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.zh-hans)。详见[第三方来源与许可](docs_cn/design.md#第三方来源与许可)和 [AI 工具使用说明](docs_cn/design.md#ai-工具使用说明)。
