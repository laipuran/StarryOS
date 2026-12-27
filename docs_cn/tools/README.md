# 开发工具

内核构建、测试调度和用例监督分别在不同环境中运行。宿主机负责安排实验和保存结果，开发容器提供固定工具链，QEMU 客体运行待测内核和用户程序。

| 入口 | 运行位置 | 职责 |
| --- | --- | --- |
| [just 与构建脚本](../development/workflow.md) | 宿主机或开发容器，按命令区分 | 启动容器、构建内核、准备测试盘、调用测试工具 |
| [xtest](xtest/README.md) | Linux 宿主机 | 安排回归、协调资源、解析断言、查询历史结果 |
| [LTP Runner](ltp-runner.md) | StarryOS 用户空间 | 串行启动 LTP 程序，限制运行时间，回收进程并输出状态 |

## 本地回归

```mermaid
flowchart LR
    X[宿主机 xtest] --> B[开发容器构建]
    B --> Q[QEMU 加载内核 ELF]
    Q --> R[LTP Runner]
    Q --> P[过滤测试或探针]
    R --> L[串口日志]
    P --> L
    L --> X
    X --> O[文本报告与 JSON]
```

`just xtest` 在宿主机使用独立的 stable Rust 工具链。定向运行、分片和探针的执行路径不同，选择入口时请核对[测试范围](../testing/execution.md#ltp-验证入口)。

## 竞赛构建

平台通过 `make all` 构建两种架构的内核和执行器辅助盘，无需安装 xtest。启动脚本在客体内挂载辅助盘并启动 Runner。清单、执行顺序和超时处理见 [Runner 执行契约](ltp-runner.md#执行契约)。

## 接口与实现

- [xtest 使用指南](xtest/README.md)：准备宿主环境、运行测试和读取结果。
- [xtest 命令参考](xtest/reference.md)：参数、退出码、历史查询和清单计划。
- [xtest JSON 输出](xtest/json.md)：自动化调用、结果字段和错误分类。
- [xtest 设计与实现](xtest/design.md)：源码隔离、任务恢复、断言归属和版本比较。
