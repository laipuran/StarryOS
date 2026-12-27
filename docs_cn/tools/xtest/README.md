# xtest 使用指南

[设计与实现](design.md) · [命令与参数](reference.md#命令与参数) · [JSON 输出](json.md) · [测试入口](../../testing/README.md)

xtest 在 Linux 宿主机启动回归、解析客体日志并保存结果。运行前按[开发环境](../../development/workflow.md#开发环境)准备固定镜像，按[测试盘准备说明](../../testing/execution.md#测试盘与执行入口)准备目标架构的公开盘。

## 安装条件与首次运行

宿主机需要 stable Rust、C 编译器和 `tools/xtest/Cargo.lock` 对应的 Cargo 缓存。SQLite 随依赖构建。在仓库根目录执行：

```sh
just xtest run rv --libc musl timerfd_create01 timerfd02
```

`just xtest` 按需离线构建工具，参数原样交给 xtest。直接运行二进制的方法见[命令参考](reference.md)。

## 选择命令

| 目的 | 宿主机入口 |
| --- | --- |
| 指定 LTP 用例，覆盖两种架构和两套 libc | `just xtest run all --libc both <用例名>` |
| 运行自定义断言 | `just xtest probe rv <源文件>` |
| 按竞赛顺序执行到指定位置 | `just xtest prefix rv --libc musl --stop-after <用例名>` |
| 运行无过滤流程 | `just xtest full rv` |
| 并行筛查或恢复中断任务 | [scan 与 resume](../../testing/parallel-testing.md) |

尖括号中的字段连同括号一起替换。每轮执行期间保持工作树内容不变。

## 查看结果

`run` 和 `full` 把一轮任务称为 Campaign。每次执行完成并成功导入后，标准输出给出运行 ID 和证据目录，标准错误输出进度。摘要按用例列出断言计数和原始日志位置，并展开前五条失败、中断或告警原文。

查询时直接运行摘要打印的命令，或按需使用 Campaign 根目录或单个 attempt 证据目录：

```sh
just xtest report <运行 ID>               # 等价于摘要中打印的 xtest report 命令
just xtest report <Campaign 根目录>       # 按 attempt 顺序查看已导入的整轮结果
just xtest report <attempt 证据目录>      # 直接从原件读取，不要求也不创建数据库
just xtest import <Campaign 根目录>       # 重导/补导入并打印运行 ID 与证据路径
```

`report` 退出 0 表示查询成功。判断测试是否通过时，检查每个用例的 `outcome`、断言计数、失败原文和原始运行的退出码。

退出码含义见[退出状态](reference.md#退出状态)。需要复查归档或重新执行时，区分 [verify、replay 与恢复](reference.md#复核原件与重跑)。
