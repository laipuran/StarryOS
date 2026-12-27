# 回归故障定位

[测试与评测](README.md) · [公开盘测试](execution.md)

## 启动参数与产物

先在原始日志中找 `Launching:`。核对 QEMU 的 `-kernel` 直接指向本轮 ELF，公开盘使用 `-snapshot`，产物目录没有裸内核 `.bin`。对实际加载的文件执行 `readelf -hlW <ELF>`，比较入口和首个 `LOAD` 的 `PhysAddr`。`make all` 的产物名分别为 `kernel-rv` 和 `kernel-la`。

| 架构 | 入口 | 首个 `LOAD` 物理地址 |
|---|---:|---:|
| RV | `0x80200000` | `0x80200000` |
| LA | `0x200040` | `0x200000` |

## 串口与内核异常

进入 LTP 后，按 [Runner](../../runner/src/main.rs) 的输出顺序核对同一 libc、同一用例。`RUN LTP CASE` 表示开始尝试启动；`TIMEOUT LTP CASE` 表示观察到限时；`FAIL LTP CASE <名称> : <状态>` 记录组长的实际退出状态，状态可以为 0。Runner 在回收组长并确认同一会话清组后才发布状态行；若清组或监控出错，已取得的真实状态仍输出一次，随后停止后续测试；未回收组长时不输出伪造状态。判断断言结果时查看原始 `TPASS`、`TFAIL`、`TBROK` 和跳过记录。

| 首个异常或现象 | 从哪里查 | 需要区分的情况 |
|---|---|---|
| `panicked at` 或创建任务时报 `ENOMEM` | [clone](../../kernel/src/syscall/task/clone.rs) → [new_user_task](../../kernel/src/task/user.rs) → [TaskInner::new](../../vendor/axtask-0.3.0-preview.2/src/task.rs) | 保存首次 panic 的下一行和回溯，按分配点区分任务栈、其他堆分配和[用户缺页](../../kernel/src/mm/aspace/mod.rs)。仅凭 `ENOMEM` 无法确定分配点。 |
| 任务退出后内存仍紧张 | [do_exit](../../kernel/src/task/ops.rs) → [exit_current、poll_gc](../../vendor/axtask-0.3.0-preview.2/src/run_queue.rs) | 分别核对父进程可读取的退出状态、`EXITED_TASKS` 队列长度和 `Arc::try_unwrap` 失败数。任务标为 `Exited` 时，栈可能仍在队列中。 |
| `leader not reaped` 或 `group still present` | [进程组信号投递](../../kernel/src/task/signal.rs) 与 [publish_fork、exit](../../vendor/starry-process-0.2.0/src/process.rs) | 前者检查 `waitpid` 是否取得组长状态；后者对比投递和清组探测时的活跃成员，核对期间新发布的子进程。 |
| tmpfs 写入时内存耗尽 | [MemoryFs](../../kernel/src/pseudofs/tmp.rs) → [CachedFile、PageCache](../../vendor/axfs-ng-0.3.0-preview.2/src/highlevel/file.rs) | 比较文件逻辑长度、实际分配的缓存页和截断或删除后释放的页数。 |
| 系统调用写回用户地址时卡住 | [mincore 写回](../../kernel/src/syscall/mm/mincore.rs) 与[缺页处理](../../kernel/src/mm/aspace/mod.rs) | 检查 `vm_write_slice` 触发缺页时是否需要再次获取调用方持有的地址空间锁。 |

## LA glibc 测试盘补充依赖

公开 LA 测试盘缺少 glibc 的 C.UTF-8 locale 和动态线程取消需要的 `libgcc_s.so.1`。需要复测相关用例时，单独生成本地镜像：

```sh
just container bash scripts/prepare-la-glibc-image.sh testdata/sdcard-la.img testdata/sdcard-la-glibc-local.img
just container make test-la TEST_IMAGE_LA=testdata/sdcard-la-glibc-local.img TEST_ONLY=glibc:libctest_testcode.sh SNAPSHOT=y
```

脚本不覆盖已有目标，不修改公开盘、公开测试程序或平台镜像。使用补充依赖的结果应与公开盘基线分开记录。

## LA lmbench 局部诊断

排查 LA lmbench 标定时，可在 `just run la` 的 BusyBox shell 用原二进制做缩小规模的对照：

```sh
cd /musl
ENOUGH=10000 ./lmbench_all lat_syscall -W 0 -N 1 -P 1 null
```

这是显式跳过自动标定的诊断运行，不替代公开盘原脚本或平台的计时结果。

原始 lmbench 日志或证据目录用[汇总脚本](../../scripts/lmbench_report.py)提取指标并对照前后版本：

```sh
python3 scripts/lmbench_report.py /tmp/opencode/<任务>/logs
python3 scripts/lmbench_report.py --base /tmp/opencode/<任务>/base --target /tmp/opencode/<任务>/candidate
python3 scripts/lmbench_report.py --base <基线目录> --target <候选目录> --json
```

脚本只汇总日志中的实测指标（中位数、范围和差值），校验组标记与日志完整性；不计算平台得分，也不替代平台回分。
