# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）本地测试状态

- 模板来源：[希冀平台初赛评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn)；保留其测试点名称、分组和逐项表格结构。
- 环境：RV64 / LA64 公开测试盘、QEMU 10.0.2、1 GiB、单核。
- 2026-12-05 RV 定向命令：`just container env MEM=1G SMP=1 SNAPSHOT=y QEMU_ARGS= just test rv ltp:access01 ltp:accept03 ltp:bind01 ltp:capget01`；补充边界回归：`just container env MEM=1G SMP=1 SNAPSHOT=y QEMU_ARGS= just test rv ltp:access01 ltp:faccessat201 ltp:faccessat202`。每个过滤用例分别运行 musl 与 glibc。
- 2026-12-06 RV LTP bind02 定向复测：初始修复验证对应官方评测提交 `27615990860e827ee5ab72ac498c344cc86360fa` 的可执行源码。固定 Dev Container、QEMU 10.0.2、1 GiB、单核；命令为 `just container env MEM=1G SMP=1 SNAPSHOT=y TEST_LTP_TIMEOUT=300 just test rv ltp:glibc:bind02 ltp:glibc:bind01 ltp:musl:bind02 ltp:musl:bind01`，每个过滤项单独构建并启动 QEMU，均使用 `-snapshot`。修复前 glibc 两次、musl 一次均为 `bind()` 成功（0 pass、1 fail、case status 1）；修复后 glibc/musl bind02 各 1/1 pass、bind01 各 7/7 pass，case 和 host status 均为 0。PR 候选基于 `daf7bd56` 再次运行同一命令，四项结果相同；QEMU 直接加载修正后的 `.elf`，没有生成裸内核 `.bin`。未见 `TBROK`、`TCONF`、超时或 panic；日志保存在 `/tmp/opencode/starryos-bind02-20261206/`，PR 基线复测日志为 `pr-base-daf7bd56.log`。
- 2026-12-07 RV capability 定向复测：官方评测提交 `27615990860e827ee5ab72ac498c344cc86360fa` 的 glibc/musl `capget02` 均为 4 pass、1 fail（负 PID 错误码不符）；`capset01`、`capset03` 均通过。默认分支工作树 `daf7bd56` 加入负 PID 校验后，glibc/musl 的 `capget02`、`capset01`、`capset03`、`capget01` 共 8 个过滤用例均无失败。固定 Dev Container、RV64、QEMU 10.0.2、1 GiB、单核、`-snapshot`；QEMU 从 `.elf` 启动，输出中仅生成 `.elf`，未生成裸内核 `.bin`。
- 2026-12-05 追加 RV `basic_testcode.sh` 定向复测：使用固定 Dev Container、1 GiB、单核、`-snapshot`，临时构造 MBR/FAT16 `vda` 并将原 EXT4 测试盘置于 `vdb`。glibc、musl 的 mount/umount 均通过；独立检查确认挂载后可读到 VFAT 标记、卸载后标记不可见。
- 2026-12-06 验证本地检查隔离：固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`；RV `basic_testcode.sh` 及 `musl:basic_testcode.sh` 均退出 0。musl/glibc 的 basic 测试组 mount/umount 均报告成功；独立脚本确认 VFAT 标记可读且卸载后不可见。启动器通过 `debugfs` 修改测试盘临时副本，原始公开测试盘不变；检查代码未编入评测 ELF。
- 2026-12-07 在官方评测提交 `27615990860e827ee5ab72ac498c344cc86360fa` 上补跑 RV LTP `bpf_map01`、`bpf_prog03` 与 `adjtimex01/02/03`；固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`SNAPSHOT=y`，分别覆盖 glibc/musl。QEMU 直接加载修正后的 `.elf` 并使用快照模式；未生成裸内核 `.bin`。逐项证据见下方 LTP 表。
- LA 集成结果（含 VFAT）：Basic 双 libc 各 60/102，合入前各 56/102；实际挂载、卸载均成功。
- 2026-12-06 LA 评测模式启动复核：默认分支 `daf7bd56`，`make contest-build-la MEM=1G SMP=1 RUN_MODE= TEST_ONLY=`，校验 LoongArch ELF 入口 `0x200040`；QEMU 10.0.2 以 `-kernel` 直接加载 ELF 和公开 EXT4 盘，`-snapshot`，不接本地 VFAT 测试夹具。日志出现两组 Basic 的开始、结束标记及 `from fd 100`；本轮限时启动检查不重新计算断言或平台分数。
- LA UnixBench：musl 脚本运行报告缺 `sort.src`；在公开盘确认 `/musl/sort.src` 和 `/glibc/sort.src` 均不存在。未重新运行完整组。
- LA 并行 LTP（最多 5 路）：逐项数据见集成工作树 `target/la-full-parallel-1g/20261205-160828-629105/ltp-cases.csv`。
- 2026-12-07 LA 平台基线 `b5667e92` 定向复测：固定 Dev Container，`SNAPSHOT=y TEST_LTP_TIMEOUT=30 just test-shards la 2`，单次构建竞赛 ELF，选取 musl/glibc 的 `getpgid01`、`close_range01` 四个分片（运行号 `20261207-133346-931355`）。两种 libc 的 `getpgid01` 均为 6 `TPASS`、1 `TFAIL`、1 `TBROK`：`getpgid(1)` 返回 `ESRCH`，`/proc/1/stat` 不存在（状态 3）。两种 libc 的 `close_range01` 均在读取 `/proc/sys/kernel/tainted` 时因 `ENOENT` 报 `TBROK`（状态 2），未验证 `close_range` 断言。其余 LTP 用例未复测。
- 2026-12-07 用户 PID/TID 修复回归：相同 Dev Container 和快照测试盘，LA 双 libc 的 `getpgid01`、`gettid01`、`clone01`、`pidfd_open01`、`tgkill01`、`set_tid_address01` 每个用例分别有 8、2、2、1、1、1 条 `TPASS`，无失败或中断（运行号 `20261207-133808-185723`、`20261207-134209-541033`）。`getpgid01` 实际读取 `/proc/1/stat`，并与 `getpgid(1)` 返回的组号 1 比较。共享代码在 RV 双 libc 复测了前四个用例，断言数与 LA 一致；其中 glibc `clone01` 首轮在用例开始前超时，单路限时 45 秒重测通过（`20261207-133935-085442`、`20261207-134154-232427`）。两架构均直接启动 ELF，构建输出目录无裸内核 `.bin`。未重跑 `close_range01` 或平台全量。
- 2026-12-07 进程组与会话回归：LA 双 libc 的 `setsid01` 修复前各有 2 条 `TFAIL`，`setpgid` 返回 `ESRCH`，但测试程序仍以 0 退出（运行号 `20261207-134357-922750`）。修复后 LA/RV × musl/glibc 四组的 `setsid01` 均报告 2 条 `TPASS`，无失败；相关 `setpgid01`、`getsid01`、`getpgid01`、`tgkill01` 分片均结束且无 `TFAIL`、`TBROK` 或 `TCONF`（运行号 `20261207-134543-049749`）。使用固定 Dev Container、双架构竞赛 ELF 和快照测试盘，未产生裸内核 `.bin`。
- 2026-12-07 `pidfd_open` 参数回归：LA 双 libc 的 `pidfd_open02` 修复前均为 2 `TPASS`、1 `TFAIL`（非法 PID 错误返回 `ESRCH`）；修复后 LA/RV × musl/glibc 各 3 `TPASS`，非法 PID 和非法 flags 返回 `EINVAL`，过期 PID 返回 `ESRCH`。`pidfd_open01/03` 四组均报告通过；RV musl `pidfd_open03` 首轮超时、单路重测通过（运行号 `20261207-134907-196860`、`20261207-135016-809579`、`20261207-135227-364122`）。
- 2026-12-07 `setpgid03`：LA/RV 双 libc 修复前各通过两个 `EPERM` 断言，exec 后 checkpoint 超时。文件映射按共享缓存和文件偏移识别 futex 后，LA 双 libc 均越过 checkpoint 并复现第三项错误：预期 `EACCES`，实际 `EPERM`（运行号 `20261207-135547-164977`）。记录成功 exec 并修正权限检查后，LA/RV 双 libc 各通过全部 3 条断言；同轮 `setpgid02`、`setsid01`、`execve01`、`futex_wake01`、`futex_wait01` 均通过（24 分片，运行号 `20261207-135826-261246`）。固定 Dev Container，QEMU 快照直接启动双架构竞赛 ELF，未生成裸内核 `.bin`。
- 2026-12-07 LA 计时与相邻 `close_range` 复测：两路运行中，glibc/musl 的 `close_range02` 各 11 项通过，`nanosleep02` 各 2 项通过；glibc `clock_nanosleep02` 7 项通过，musl 6 通过、1 失败；`nanosleep01` 的 glibc 为 6 通过、1 失败，musl 为 5 通过、2 失败（`20261207-140313-185809`）。单路复测中 glibc `nanosleep01`、musl `clock_nanosleep02` 均为 5 通过、2 失败，musl `nanosleep01` 7 项通过（`20261207-140444-140062`）。单路失败不能归因于并行调度；`close_range01` 未重新验证。
- 同环境单路 10 kHz 临时对照（默认 5 kHz 不变）：glibc `nanosleep01` 4 项通过、3 项失败；musl `clock_nanosleep02` 在准备阶段超时，未取得计时断言（`target/timing-probe/20261207-140846-038794`）。
- LA 短睡眠补测：定时器探针以 128 事件为一批，前几批到期至扫描均值约 84–103 µs；串口采样本身引入约 14–15 ms 的恢复离群值，不能拿它估算正常恢复延迟（`20261207-141849-959372`）。去掉探针并试验原地摘除到期事件后，目标两项首轮各 7 通过（`20261207-142100-179317`），后续矩阵 LA 两组 `clock_nanosleep02` 和两组 `nanosleep01` 仍超限（`20261207-142221-116497`）。未保留该内核改动。
- LA 单路短睡眠三项单变量试验未能同时通过两个目标：TCFG 合并为一次写入（`20261207-143659-154972`）留下 glibc `clock_nanosleep02` 1 项失败、musl `nanosleep01` 3 项失败；唤醒时请求抢占 idle（`20261207-143924-253490`）留下目标两组 3、4 项失败；去除唤醒调试字符串分配（`20261207-144642-447710`）让 musl `clock_nanosleep02` 7 项通过，glibc `nanosleep01` 仍 2 项失败。三项均未保留为修复。
- LA 单路配对探针测得 1462 个样本平均分段：到期到执行 Waker 111 µs、执行 Waker 72 µs、Waker 返回到等待线程恢复 54 µs（`20261207-144830-229403`）。按最早截止时间额外触发 IRQ 的试验未通过：三个目标仍有超限，musl `nanosleep01` 准备阶段中断；`nanosleep02`、`futex_wait01` 双 libc 通过（`20261207-145142-638520`）。已移除探针和该候选。
- 撤除探针后的 LA 复核：`close_range01` 双 libc 各 4 项通过；glibc `nanosleep01` 4 通过、3 失败，musl `clock_nanosleep02` 在准备阶段超时（`20261207-145427-411199`）。同一 ELF 改用 `-accel tcg,thread=single` 后，两项短睡眠仍各 4 通过、3 失败（`target/timing-tcg-single/20261207-145642-565044`）。
- 最终 LA 调度对照：同一竞赛 ELF、单路，交替自由调度和固定容器 CPU 0、CPU 1。自由调度两轮的 musl `clock_nanosleep02` 各 3 失败、glibc `nanosleep01` 分别 2/3 失败；两个 CPU 的固定轮次中两项各 7 通过（`target/timing-affinity`）。通过 `TEST_CPU_AFFINITY=0 just test-shards la 1` 复测，两种 libc 的 `clock_nanosleep02`、`nanosleep01`、`nanosleep02`、`close_range01` 分别各 7、7、2、4 项通过（`20261207-150652-627695`）。该对照未更改内核、测试阈值或线上评测设置。
- LA `close_range01` 双 libc 原始用例仍在 taint 前置检查报 `TBROK`（`20261207-142100-179317`）。私有测试盘上的独立静态 glibc 探针验证了 `CLONE_FILES` 下普通关闭、`UNSHARE`、`CLOEXEC` 和组合四种模式，均通过；检查范围内 fd 1000、范围外 fd 42 和父表是否受影响。不覆盖 LTP 的挂载矩阵或 taint 检查。
- `close_range01` 修复回归：原版 LTP 在 LA/RV × musl/glibc 四组均通过 tmpfs 上四种 fd 操作，各 4 `TPASS`、0 失败或中断。`close_range02` 四组各 11 项通过；RV musl 首轮 `waitpid` 被 `EINTR` 中断，单路重跑通过。`munmap01` 四组均报告通过。固定 Dev Container、快照测试盘直接加载竞赛 ELF，无裸内核 `.bin`（`20261207-144147-347742`、`20261207-144249-097205`、`20261207-144453-653978`）。新节点仅报告已接入的内核告警，不宣称覆盖 Linux 全部 taint 类型。
- LA 等待与中断复测：固定 Dev Container、单路绑定容器 CPU 0、竞赛 ELF 和原盘快照。`waitpid01` 双 libc 各 126 通过、2 跳过（core dump 限制），`waitpid03`、`waitid01/02` 双 libc 各 2、5、1 通过；musl `waitid03–11`、`waitpid04/06–13` 与 `wait401–403` 分片都报告通过。`close_range02`、`futex_wait01` 双 libc 各 11、4 通过，本轮未复现间歇 `waitpid EINTR`，未修改等待实现（`20261208-033655-829794`、`20261208-033749-710403`、`20261208-033832-478724`、`20261208-033939-273960`）。
- LA 独立 Debian 12 宿主对照：SHA-256 核验同一竞赛 ELF 与公开测试盘；使用固定镜像提取的 QEMU 10.0.2 和运行库，单核、1 GiB、快照直接启动 ELF。自由调度两轮中，musl `clock_nanosleep02` 分别为准备阶段中断、2 通过/5 失败，glibc `nanosleep01` 分别为 2/5、3/4；绑 CPU 0 时分别为 6/1、7/0，绑 CPU 1 时均为 7/0。未改内核、客体配置或 LTP 阈值。
- Debian x86_64 原生时钟对照：同一宿主用 `clock_nanosleep(CLOCK_MONOTONIC)` 分别测 10 ms、25 ms，每档每轮 100 次，两轮自由调度各与一轮绑核运行交替。全部 800 个样本均未超出请求 450 µs，平均超时 138.2–151.6 µs、单样本最大 264.1 µs。原生路径不经过 QEMU 或 LA 客体，仅用于排除该采样期间宿主原生睡眠普遍超限，不能单独归因到 QEMU 或客体内核。
- 同一 Debian 宿主、同一 QEMU 10.0.2、同一个静态 LoongArch 探针，用 Debian Linux `7.3.8+deb14-loong64` 和 StarryOS 客体交替各跑四轮，每轮每档 100 次。无绑核两轮，Linux/StarryOS 在 10 ms 档平均超时分别为 302–334/482–574 µs；25 ms 档为 382–400/614–678 µs，单样本超出 450 µs 的次数为 2/100、12/100 对 99/100、99/100。固定 CPU 0/1 后差距缩小，25 ms 平均超时分别为 346–354/400–404 µs。两客体均无提前唤醒；此为同探针诊断，不代替原版 LTP。
- LA 空闲 deadline 候选：仅在进入 idle 时为最早等待事件重新编程，离开 idle 时恢复周期 tick。固定 Dev Container 单路中，`clock_nanosleep02` 和 `nanosleep01` 双 libc 仍分别各失败 2、3 项；`nanosleep02` 与 `futex_wait01` 通过（`20261208-041707-620241`）。同一 Debian 私有测试盘无绑核 ABBA 对照，25 ms 平均额外等待由基线 609–663 µs 增至候选 830–863 µs。已撤除候选，不调整内核参数和阈值。
- 同一 Debian 探针期间读取 StarryOS `/proc/interrupts`：原 ELF 增加 19,194 次定时 IRQ，空闲 deadline 候选增加 976 次（降低约 95%）；25 ms 平均额外等待反而从 618 µs 增至 812 µs。候选确实抑制了周期中断，但不足以改善该环境中的延迟。
- Debian CPU 0/1 是同一物理核的 SMT 线程；另选三个不同物理核（逻辑 CPU 2、4、6）各测一轮。StarryOS 原 ELF 的 25 ms 平均额外等待为 394–396 µs，每轮仍有 2–4/100 个样本超出 450 µs。绑核改善并非只发生在 CPU 0/1，但仍不能消除尾延迟。
- Debian QEMU 线程 affinity 单轮拆分对照：25 ms 平均额外等待为自由调度 492 µs、仅主线程固定 CPU 2 为 512 µs、仅 vCPU 固定为 591 µs、进程全部线程固定为 399 µs；分别有 58、68、97、4 个样本超出 450 µs。单独绑 vCPU 不等价于绑定整个 QEMU；本轮不足以认定具体跨线程机制。
- 固定 QEMU 主线程和 vCPU 到同一个逻辑 CPU（2:2），StarryOS 的 25 ms 档两轮平均额外等待 392–398 µs；固定到同物理核的不同 SMT 线程（2:3）增至 692 µs，分到不同物理核（2:4、4:2）为 572–596 µs。LA Linux 用同探针测同样放置，2:2 为 349–358 µs、2:3 为 312 µs、2:4 为 378 µs；未出现 StarryOS 同量级差异。
- 不绑核测量时钟读取：LA Linux 的 libc `clock_gettime` 约 0.21 µs、直接 syscall 0.47–0.53 µs；StarryOS 两条路径约 1.39–1.53 µs。强制两客体使用同一个直接 syscall 计时，25 ms 睡眠平均额外等待仍为 Linux 373–409 µs、StarryOS 585–606 µs，差距不是读取时钟或 vDSO 的开销。
- LA 硬件周期候选以原 5 kHz 自动重装替代每次 IRQ 从 vCPU 重装寄存器。正式接口下，本地无绑核 LA/RV `clock_nanosleep02`、`nanosleep01`、`nanosleep02` 四组各 7、7、2 通过；`clock_nanosleep01` 各 12 通过、2 个 libc 包装层 `TCONF`；LA musl `futex_wait01` 首轮 `waitpid EINTR`，单独重跑 4 项通过（`20261208-043147-349776`、`20261208-043546-601985`）。Debian 无绑核同探针的 10 ms 档平均额外等待改善（基线 590–601 µs，候选 330–357 µs），但 1 ms 档超过 450 µs 从 1–2/100 增至 59–60/100；Debian 原版 LTP 仍超限或中断。已撤回候选。
- Debian 同一基线 ELF 不绑核，25 ms 档用 TCG `thread=single` 平均额外等待 603–619 µs，`thread=multi` 为 604–605 µs；各 99–100/100 样本超出 450 µs。将 QEMU 初始线程的宿主 timer slack 从 50 µs 降为 1 ns 后，两轮仍有 82/100 和 100/100 超限（默认 97/100 和 100/100）；这两项均不能替代内核修复。
- 跳过 QEMU `IDLE` 的纯忙等试验在 Debian 无绑核让 10/25 ms 两档各 200 样本均不超出 450 µs，双 libc `clock_nanosleep02` 和 `nanosleep01` 各 7/7；会空耗 vCPU，未作为修复。仅在末尾 2 ms 轮询并主动处理到期事件，本地四组各 7/7（`20261208-084154-643226`），Debian 仍有 3/4 组超限；提前重编程至轮询窗口入口也未通过（`20261208-084721-247558`）。屏蔽本核 IRQ 至 `IDLE` 返回的实验未稳定改善 25 ms 档。
- Debian 分段检查仅限 2 ms 主动轮询候选：600 次睡眠的 592 次由 idle 直接处理，到期至发现通常不足 2 µs。以 25 ms 档为例，从到期到 future 恢复平均 186–203 µs，Waker 执行约 74–86 µs；用户态平均额外等待仍为 351–390 µs。接下来应区分唤醒、切换和 syscall 边界，而不是仅调整 IRQ 触发时间。
- LA QEMU 短睡眠修复：周期中断从 5 kHz 降至 1 kHz，轮转时间片仍为 1 ms；仅在最近定时器到期前最多 2 ms 保持 vCPU 活跃。固定 Dev Container、QEMU 10.0.2、1 GiB、单核、不绑核，LA 双 libc 的 `clock_nanosleep02`、`nanosleep01` 各 7 项通过；`nanosleep02`、`futex_wait01`、`close_range01` 分别各 2、4、4 项通过；`clock_nanosleep01` 各 12 项通过，2 个坏指针包装层子项 `TCONF`（运行号 `20261208-091259-367538`）。LA/RV 双 libc 的 `sched_yield01` 均有 1 项通过，RV glibc 首轮未进入用例，单独重跑通过（`20261208-091746-061475`、`20261208-092510-638998`）。
- Debian 12 同版 QEMU、不绑核、原测试盘快照：相同 LA 测试 ELF 的两轮 `clock_nanosleep02`、`nanosleep01` 双 libc 全部各 7/7。单独 25 ms 探针平均额外等待从基线 592–600 µs 降至 287–293 µs，超过 450 µs 从 193/200 降至 0/200；10 ms 档亦为 0/200，1 ms 档仍有 2/200 离群且未提前返回。两轮探针宿主 CPU 时间从 2.59–2.63 s 降至 1.92–1.94 s（日志 `accepted-*-probe.*.log`）。该探针不代替 LTP 断言；未复测线上平台。
- `make all` 生成双架构评测 ELF，LA/RV 入口分别为 `0x200040`、`0x80200000`，无裸内核 `.bin`；LA 默认评测 ELF 在 Debian QEMU 快照下直接启动并运行到双 libc Basic 结束标记，不据此计入 Basic 断言。RV 配置仍为 5 kHz；RV musl `clock_nanosleep02` 首轮、重跑和未含 LA 改动的 `92857ec6` 基线均在准备阶段 `TBROK`，未覆盖计时断言（`20261208-091259-367538`、`20261208-091659-001695`、`20261208-092239-523360`）。
- 本轮 RV 验证范围为 glibc、musl basic 的 mount/umount 及独立 VFAT 标记可见性检查；`scripts/run-contest.sh` 的 QEMU 信号中断清理路径未单独注入信号验证，仍属未验证范围。

- 评测分派顺序：固定 Dev Container 中，`sh -n src/init.sh` 通过；执行实际全量分派段，使用短脚本记录调用顺序，确认 LTP musl/glibc 串行排在 UnixBench musl/glibc 之前。缺少 musl UnixBench 时仍调用两套 LTP；缺少 musl LTP 时仍调用 glibc LTP。此轮只验证分派，不计入 LTP 断言或平台分数。

## 测试点状态一览

| 测试点 | glibc-LA | glibc-RV | musl-LA | musl-RV |
| --- | --- | --- | --- | --- |
| basic | 60/102 断言通过 | mount、umount 均通过 | 60/102 断言通过 | mount、umount 均通过 |
| busybox | 54/55；未见 `busybox kill 10` 同名结果行 | 部分完成 | 54/55；未见 `busybox kill 10` 同名结果行 | 逐项见下表 |
| cyclictest | 四项均报告 success | 已运行；逐项状态见下表 | 四项失败；公开盘 musl 包装函数返回 `ENOSYS` | 已运行；逐项状态见下表 |
| iozone | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 |
| iperf | 六项报告 success | 已运行；逐项状态见下表 | 六项报告 success | 已运行；逐项状态见下表 |
| libcbench | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 |
| libctest | 177/220 | 有明确 FAIL 记录 | 215/220 | 部分完成 |
| lmbench | 已启动但测试组超时 | 已运行；逐项状态见下表 | 已启动但测试组超时 | 已运行；逐项状态见下表 |
| ltp | 454 TFAIL、992 TCONF、147 未完成 | 定向结果见下表 | 465 TFAIL、1005 TCONF、105 未完成 | 定向结果见下表 |
| lua | 9/9 | 通过 | 9/9 | 通过 |
| netperf | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 |

## basic-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过| 通过（3/3） |  |
| test_chdir | 通过| 通过（3/3） |  |
| test_clone | 通过| 通过（4/4） |  |
| test_close | 通过| 通过（2/2） |  |
| test_dup | 通过| 通过（2/2） |  |
| test_dup2 | 通过| 未通过（0/2） |  |
| test_execve | 通过| 部分通过（1/3） |  |
| test_exit | 通过| 部分通过（1/2） |  |
| test_fork | 通过| 通过（3/3） |  |
| test_fstat | 通过| 通过（3/3） |  |
| test_getcwd | 通过| 通过（2/2） |  |
| test_getdents | 通过| 部分通过（3/5） |  |
| test_getpid | 通过| 部分通过（1/3） |  |
| test_getppid | 通过| 通过（2/2） |  |
| test_gettimeofday | 通过| 部分通过（1/3） |  |
| test_mkdir | 通过| 通过（3/3） |  |
| test_mmap | 通过| 部分通过（2/3） |  |
| test_mount | 通过| 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_munmap | 通过| 部分通过（2/4） |  |
| test_open | 通过| 部分通过（1/3） |  |
| test_openat | 通过| 部分通过（3/4） |  |
| test_pipe | 通过| 部分通过（1/4） |  |
| test_read | 通过| 部分通过（1/3） |  |
| test_sleep | 通过| 部分通过（1/2） |  |
| test_times | 通过| 部分通过（1/6） |  |
| test_umount | 通过| 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_uname | 通过| 通过（2/2） |  |
| test_unlink | 通过| 部分通过（1/2） |  |
| test_wait | 通过| 部分通过（1/4） |  |
| test_waitpid | 通过| 部分通过（1/4） |  |
| test_write | 通过| 部分通过（1/2） |  |
| test_yield | 通过| 通过（4/4） |  |

## basic-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过| 通过（3/3） |  |
| test_chdir | 通过| 通过（3/3） |  |
| test_clone | 通过| 通过（4/4） |  |
| test_close | 通过| 通过（2/2） |  |
| test_dup | 通过| 通过（2/2） |  |
| test_dup2 | 通过| 未通过（0/2） |  |
| test_execve | 通过| 部分通过（1/3） |  |
| test_exit | 通过| 部分通过（1/2） |  |
| test_fork | 通过| 通过（3/3） |  |
| test_fstat | 通过| 通过（3/3） |  |
| test_getcwd | 通过| 通过（2/2） |  |
| test_getdents | 通过| 部分通过（3/5） |  |
| test_getpid | 通过| 部分通过（1/3） |  |
| test_getppid | 通过| 通过（2/2） |  |
| test_gettimeofday | 通过| 部分通过（1/3） |  |
| test_mkdir | 通过| 通过（3/3） |  |
| test_mmap | 通过| 部分通过（2/3） |  |
| test_mount | 通过| 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_munmap | 通过| 部分通过（2/4） |  |
| test_open | 通过| 部分通过（1/3） |  |
| test_openat | 通过| 部分通过（3/4） |  |
| test_pipe | 通过| 部分通过（1/4） |  |
| test_read | 通过| 部分通过（1/3） |  |
| test_sleep | 通过| 部分通过（1/2） |  |
| test_times | 通过| 部分通过（1/6） |  |
| test_umount | 通过| 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_uname | 通过| 通过（2/2） |  |
| test_unlink | 通过| 部分通过（1/2） |  |
| test_wait | 通过| 部分通过（1/4） |  |
| test_waitpid | 通过| 部分通过（1/4） |  |
| test_write | 通过| 部分通过（1/2） |  |
| test_yield | 通过| 通过（4/4） |  |

## busybox-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| busybox [ -f test.txt ] | 通过 | 通过 |  |
| busybox ash -c exit | 通过 | 通过 |  |
| busybox basename /aaa/bbb | 通过 | 通过 |  |
| busybox cal | 通过 | 通过 |  |
| busybox cat test.txt | 通过 | 通过 |  |
| busybox clear | 通过 | 通过 |  |
| busybox cp busybox_cmd.txt busybox_cmd.bak | 通过 | 通过 |  |
| busybox cut -c 3 test.txt | 通过 | 通过 |  |
| busybox date | 通过 | 通过 |  |
| busybox df | 通过 | 通过 |  |
| busybox dirname /aaa/bbb | 通过 | 通过 |  |
| busybox dmesg | 通过 | 通过 |  |
| busybox du | 通过 | 通过 |  |
| busybox echo "#### file opration test" | 通过 | 通过 |  |
| busybox echo "#### independent command test" | 通过 | 通过 |  |
| busybox echo "1111111" >> test.txt | 通过 | 通过 |  |
| busybox echo "2222222" >> test.txt | 通过 | 通过 |  |
| busybox echo "aaaaaaa" >> test.txt | 通过 | 通过 |  |
| busybox echo "bbbbbbb" >> test.txt | 通过 | 通过 |  |
| busybox echo "ccccccc" >> test.txt | 通过 | 通过 |  |
| busybox echo "hello world" > test.txt | 通过 | 通过 |  |
| busybox expr 1 + 1 | 通过 | 通过 |  |
| busybox false | 通过 | 通过 |  |
| busybox find -name "busybox_cmd.txt" | 通过 | 通过 |  |
| busybox free | 通过 | 通过 |  |
| busybox grep hello busybox_cmd.txt | 通过 | 通过 |  |
| busybox head test.txt | 通过 | 通过 |  |
| busybox hexdump -C test.txt | 通过 | 通过 |  |
| busybox hwclock | 通过 | 通过 |  |
| busybox kill 10 | 无法判定（未见同名测试点的 success/fail 行） | 无法判定（未见同名测试点的 success/fail 行） |  |
| busybox ls | 通过 | 通过 |  |
| busybox md5sum test.txt | 通过 | 通过 |  |
| busybox mkdir test_dir | 通过 | 通过 |  |
| busybox more test.txt | 通过 | 通过 |  |
| busybox mv test_dir test | 通过 | 通过 |  |
| busybox od test.txt | 通过 | 通过 |  |
| busybox ps | 通过 | 通过 |  |
| busybox pwd | 通过 | 通过 |  |
| busybox rm busybox_cmd.bak | 通过 | 通过 |  |
| busybox rm test.txt | 通过 | 通过 |  |
| busybox rmdir test | 通过 | 通过 |  |
| busybox sh -c exit | 通过 | 通过 |  |
| busybox sleep 1 | 通过 | 通过 |  |
| busybox sort test.txt \\| ./busybox uniq | 通过 | 通过 |  |
| busybox stat test.txt | 通过 | 通过 |  |
| busybox strings test.txt | 通过 | 通过 |  |
| busybox tail test.txt | 通过 | 通过 |  |
| busybox touch test.txt | 通过 | 通过 |  |
| busybox true | 通过 | 通过 |  |
| busybox uname | 通过 | 通过 |  |
| busybox uptime | 通过 | 通过 |  |
| busybox wc test.txt | 通过 | 通过 |  |
| busybox which ls | 通过 | 通过 |  |

## busybox-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| busybox [ -f test.txt ] | 通过 | 通过 |  |
| busybox ash -c exit | 通过 | 通过 |  |
| busybox basename /aaa/bbb | 通过 | 通过 |  |
| busybox cal | 通过 | 通过 |  |
| busybox cat test.txt | 通过 | 通过 |  |
| busybox clear | 通过 | 通过 |  |
| busybox cp busybox_cmd.txt busybox_cmd.bak | 通过 | 通过 |  |
| busybox cut -c 3 test.txt | 通过 | 通过 |  |
| busybox date | 通过 | 通过 |  |
| busybox df | 通过 | 通过 |  |
| busybox dirname /aaa/bbb | 通过 | 通过 |  |
| busybox dmesg | 通过 | 通过 |  |
| busybox du | 通过 | 通过 |  |
| busybox echo "#### file opration test" | 通过 | 通过 |  |
| busybox echo "#### independent command test" | 通过 | 通过 |  |
| busybox echo "1111111" >> test.txt | 通过 | 通过 |  |
| busybox echo "2222222" >> test.txt | 通过 | 通过 |  |
| busybox echo "aaaaaaa" >> test.txt | 通过 | 通过 |  |
| busybox echo "bbbbbbb" >> test.txt | 通过 | 通过 |  |
| busybox echo "ccccccc" >> test.txt | 通过 | 通过 |  |
| busybox echo "hello world" > test.txt | 通过 | 通过 |  |
| busybox expr 1 + 1 | 通过 | 通过 |  |
| busybox false | 通过 | 通过 |  |
| busybox find -name "busybox_cmd.txt" | 通过 | 通过 |  |
| busybox free | 通过 | 通过 |  |
| busybox grep hello busybox_cmd.txt | 通过 | 通过 |  |
| busybox head test.txt | 通过 | 通过 |  |
| busybox hexdump -C test.txt | 通过 | 通过 |  |
| busybox hwclock | 通过 | 通过 |  |
| busybox kill 10 | 无法判定（未见同名测试点的 success/fail 行） | 无法判定（未见同名测试点的 success/fail 行） |  |
| busybox ls | 通过 | 通过 |  |
| busybox md5sum test.txt | 通过 | 通过 |  |
| busybox mkdir test_dir | 通过 | 通过 |  |
| busybox more test.txt | 通过 | 通过 |  |
| busybox mv test_dir test | 通过 | 通过 |  |
| busybox od test.txt | 通过 | 通过 |  |
| busybox printf "abcn" | 通过 | 通过 | LA musl 复测报告该命令 success |
| busybox ps | 通过 | 通过 |  |
| busybox pwd | 通过 | 通过 |  |
| busybox rm busybox_cmd.bak | 通过 | 通过 |  |
| busybox rm test.txt | 通过 | 通过 |  |
| busybox rmdir test | 通过 | 通过 |  |
| busybox sh -c 'sleep 5' & ./busybox kill $! | 通过 | 通过 |  |
| busybox sh -c exit | 通过 | 通过 |  |
| busybox sleep 1 | 通过 | 通过 |  |
| busybox sort test.txt \\| ./busybox uniq | 通过 | 通过 |  |
| busybox stat test.txt | 通过 | 通过 |  |
| busybox strings test.txt | 通过 | 通过 |  |
| busybox tail test.txt | 通过 | 通过 |  |
| busybox touch test.txt | 通过 | 通过 |  |
| busybox true | 通过 | 通过 |  |
| busybox uname | 通过 | 通过 |  |
| busybox uptime | 通过 | 通过 |  |
| busybox wc test.txt | 通过 | 通过 |  |
| busybox which ls | 通过 | 通过 |  |

## cyclictest-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest STRESS_P1 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest STRESS_P8 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |

## cyclictest-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest STRESS_P1 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest STRESS_P8 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |

2026-12-06 在固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 定向复测。四项均报 `unable to get scheduler parameters`。反汇编公开盘 `/musl/lib/libc.so`，三个 `sched_getparam`、`sched_getscheduler`、`sched_setscheduler` 包装函数直接返回 `-38`（`ENOSYS`），没有执行 syscall；本次定位不改变上表失败状态。

## iozone-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone fwrite/fread 4 fwriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwrite/pread 4 pread readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 random readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 random writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 reverse readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 stride readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 re-readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |

LA 复测：两进程、64 KiB、4 KiB 记录的写入、重写、读取、重读均输出吞吐数据，无段错误。未复测上表的赛题四进程配置。

## iozone-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone fwrite/fread 4 fwriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwrite/pread 4 pread readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 random readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 random writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone random-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 reverse readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone read-backwards 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone stride-read 4 stride readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 re-readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| iozone write/read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |

LA 复测：两进程、64 KiB、4 KiB 记录的写入、重写、读取、重读均输出吞吐数据，无段错误。未复测上表的赛题四进程配置。

## iperf-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf BASIC_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |

## iperf-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 通过 | 通过 |  |
| iperf BASIC_UDP (Mbits/sec) | 通过 | 通过 |  |
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |

## libcbench-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_big2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_bubble (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_sparse (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_thread_local (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_thread_stress (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_tiny1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_tiny2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_uselesslock (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_compile ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("a{25}b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_stdio_putcgetc (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_memset (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strchr (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strlen (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_utf8_bigbuf (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_utf8_onebyone (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |

## libcbench-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_big2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_bubble (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_sparse (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_thread_local (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_thread_stress (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_tiny1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_malloc_tiny2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_pthread_uselesslock (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_compile ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("a{25}b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_stdio_putcgetc (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_memset (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strchr (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strlen (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_utf8_bigbuf (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_utf8_onebyone (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |

## libctest-musl

LA 复测的整个 musl 组输出 217 个 `Pass!`（含静态和动态用例）；两个 `pthread_robust_detach` 变体仍伴随内核 `BadAddress` 日志。

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libctest dynamic argv | 通过 | 通过 |  |
| libctest dynamic basename | 通过 | 通过 |  |
| libctest dynamic clocale_mbfuncs | 通过 | 通过 |  |
| libctest dynamic clock_gettime | 通过 | 通过 |  |
| libctest dynamic crypt | 未见该变体的单项输出 | 未见该变体的单项输出 |  |
| libctest dynamic daemon_failure | 通过 | 通过 |  |
| libctest dynamic dirname | 通过 | 通过 |  |
| libctest dynamic dlopen | 通过 | 通过 |  |
| libctest dynamic dn_expand_empty | 通过 | 通过 |  |
| libctest dynamic dn_expand_ptr_0 | 通过 | 通过 |  |
| libctest dynamic env | 通过 | 通过 |  |
| libctest dynamic fdopen | 通过 | 通过 |  |
| libctest dynamic fflush_exit | 通过 | 通过 |  |
| libctest dynamic fgets_eof | 通过 | 通过 |  |
| libctest dynamic fgetwc_buffering | 通过 | 通过 |  |
| libctest dynamic fnmatch | 通过 | 通过 |  |
| libctest dynamic fpclassify_invalid_ld80 | 通过 | 通过 |  |
| libctest dynamic fscanf | 通过 | 通过 |  |
| libctest dynamic ftello_unflushed_append | 通过 | 通过 |  |
| libctest dynamic fwscanf | 通过 | 通过 |  |
| libctest dynamic getpwnam_r_crash | 通过 | 通过 |  |
| libctest dynamic getpwnam_r_errno | 通过 | 通过 |  |
| libctest dynamic iconv_open | 通过 | 通过 |  |
| libctest dynamic iconv_roundtrips | 通过 | 通过 |  |
| libctest dynamic inet_ntop_v4mapped | 通过 | 通过 |  |
| libctest dynamic inet_pton | 通过 | 通过 |  |
| libctest dynamic inet_pton_empty_last_field | 通过 | 通过 |  |
| libctest dynamic iswspace_null | 通过 | 通过 |  |
| libctest dynamic lrand48_signextend | 通过 | 通过 |  |
| libctest dynamic lseek_large | 通过 | 通过 |  |
| libctest dynamic malloc_0 | 通过 | 通过 |  |
| libctest dynamic mbc | 通过 | 通过 |  |
| libctest dynamic mbsrtowcs_overflow | 通过 | 通过 |  |
| libctest dynamic memmem_oob | 通过 | 通过 |  |
| libctest dynamic memmem_oob_read | 通过 | 通过 |  |
| libctest dynamic memstream | 通过 | 通过 |  |
| libctest dynamic mkdtemp_failure | 通过 | 通过 |  |
| libctest dynamic mkstemp_failure | 通过 | 通过 |  |
| libctest dynamic printf_1e9_oob | 通过 | 通过 |  |
| libctest dynamic printf_fmt_g_round | 通过 | 通过 |  |
| libctest dynamic printf_fmt_g_zeros | 通过 | 通过 |  |
| libctest dynamic printf_fmt_n | 通过 | 通过 |  |
| libctest dynamic pthread_cancel | 通过 | 通过 |  |
| libctest dynamic pthread_cancel_points | 通过 | 通过 |  |
| libctest dynamic pthread_cond | 通过 | 通过 |  |
| libctest dynamic pthread_cond_smasher | 通过 | 通过 |  |
| libctest dynamic pthread_condattr_setclock | 通过 | 通过 |  |
| libctest dynamic pthread_exit_cancel | 通过 | 通过 |  |
| libctest dynamic pthread_once_deadlock | 通过 | 通过 |  |
| libctest dynamic pthread_robust_detach | 通过 | 通过 | LA 复测：Pass!；仍有 robust-list BadAddress 日志 |
| libctest dynamic pthread_rwlock_ebusy | 通过 | 通过 |  |
| libctest dynamic pthread_tsd | 通过 | 通过 |  |
| libctest dynamic putenv_doublefree | 通过 | 通过 |  |
| libctest dynamic qsort | 通过 | 通过 |  |
| libctest dynamic random | 通过 | 通过 |  |
| libctest dynamic regex_backref_0 | 通过 | 通过 |  |
| libctest dynamic regex_bracket_icase | 通过 | 通过 |  |
| libctest dynamic regex_ere_backref | 通过 | 通过 |  |
| libctest dynamic regex_escaped_high_byte | 通过 | 通过 |  |
| libctest dynamic regex_negated_range | 通过 | 通过 |  |
| libctest dynamic regexec_nosub | 通过 | 通过 |  |
| libctest dynamic rewind_clear_error | 通过 | 通过 |  |
| libctest dynamic rlimit_open_files | 通过 | 通过 |  |
| libctest dynamic scanf_bytes_consumed | 通过 | 通过 |  |
| libctest dynamic scanf_match_literal_eof | 通过 | 通过 |  |
| libctest dynamic scanf_nullbyte_char | 通过 | 通过 |  |
| libctest dynamic search_hsearch | 通过 | 通过 |  |
| libctest dynamic search_insque | 通过 | 通过 |  |
| libctest dynamic search_lsearch | 通过 | 通过 |  |
| libctest dynamic search_tsearch | 通过 | 通过 |  |
| libctest dynamic sem_init | 通过 | 通过 |  |
| libctest dynamic setjmp | 通过 | 通过 |  |
| libctest dynamic setvbuf_unget | 通过 | 通过 |  |
| libctest dynamic sigprocmask_internal | 通过 | 通过 |  |
| libctest dynamic snprintf | 通过 | 通过 |  |
| libctest dynamic socket | 通过 | 通过 |  |
| libctest dynamic sscanf | 通过 | 通过 |  |
| libctest dynamic sscanf_eof | 通过 | 通过 |  |
| libctest dynamic sscanf_long | 通过 | 通过 |  |
| libctest dynamic stat | 通过 | 通过 |  |
| libctest dynamic statvfs | 通过 | 通过 |  |
| libctest dynamic strftime | 通过 | 通过 |  |
| libctest dynamic string | 通过 | 通过 |  |
| libctest dynamic string_memcpy | 通过 | 通过 |  |
| libctest dynamic string_memmem | 通过 | 通过 |  |
| libctest dynamic string_memset | 通过 | 通过 |  |
| libctest dynamic string_strchr | 通过 | 通过 |  |
| libctest dynamic string_strcspn | 通过 | 通过 |  |
| libctest dynamic string_strstr | 通过 | 通过 |  |
| libctest dynamic strptime | 通过 | 通过 |  |
| libctest dynamic strtod | 通过 | 通过 |  |
| libctest dynamic strtod_simple | 通过 | 通过 |  |
| libctest dynamic strtof | 通过 | 通过 |  |
| libctest dynamic strtol | 通过 | 通过 |  |
| libctest dynamic strtold | 通过 | 通过 |  |
| libctest dynamic strverscmp | 通过 | 通过 |  |
| libctest dynamic swprintf | 通过 | 通过 |  |
| libctest dynamic syscall_sign_extend | 通过 | 通过 |  |
| libctest dynamic tgmath | 通过 | 通过 |  |
| libctest dynamic time | 通过 | 通过 |  |
| libctest dynamic tls_get_new_dtv | 通过 | 通过 |  |
| libctest dynamic tls_init | 通过 | 通过 |  |
| libctest dynamic tls_local_exec | 通过 | 通过 |  |
| libctest dynamic udiv | 通过 | 通过 |  |
| libctest dynamic ungetc | 通过 | 通过 |  |
| libctest dynamic uselocale_0 | 通过 | 通过 |  |
| libctest dynamic utime | 通过 | 通过 |  |
| libctest dynamic wcsncpy_read_overflow | 通过 | 通过 |  |
| libctest dynamic wcsstr | 通过 | 通过 |  |
| libctest dynamic wcsstr_false_negative | 通过 | 通过 |  |
| libctest dynamic wcstol | 通过 | 通过 |  |
| libctest static argv | 通过 | 通过 |  |
| libctest static basename | 通过 | 通过 |  |
| libctest static clocale_mbfuncs | 通过 | 通过 |  |
| libctest static clock_gettime | 通过 | 通过 |  |
| libctest static crypt | 未见该变体的单项输出 | 未见该变体的单项输出 |  |
| libctest static daemon_failure | 通过 | 通过 |  |
| libctest static dirname | 通过 | 通过 |  |
| libctest static dn_expand_empty | 通过 | 通过 |  |
| libctest static dn_expand_ptr_0 | 通过 | 通过 |  |
| libctest static env | 通过 | 通过 |  |
| libctest static fdopen | 通过 | 通过 |  |
| libctest static fflush_exit | 通过 | 通过 |  |
| libctest static fgets_eof | 通过 | 通过 |  |
| libctest static fgetwc_buffering | 通过 | 通过 |  |
| libctest static fnmatch | 通过 | 通过 |  |
| libctest static fpclassify_invalid_ld80 | 通过 | 通过 |  |
| libctest static fscanf | 通过 | 通过 |  |
| libctest static ftello_unflushed_append | 通过 | 通过 |  |
| libctest static fwscanf | 通过 | 通过 |  |
| libctest static getpwnam_r_crash | 通过 | 通过 |  |
| libctest static getpwnam_r_errno | 通过 | 通过 |  |
| libctest static iconv_open | 通过 | 通过 |  |
| libctest static iconv_roundtrips | 通过 | 通过 |  |
| libctest static inet_ntop_v4mapped | 通过 | 通过 |  |
| libctest static inet_pton | 通过 | 通过 |  |
| libctest static inet_pton_empty_last_field | 通过 | 通过 |  |
| libctest static iswspace_null | 通过 | 通过 |  |
| libctest static lrand48_signextend | 通过 | 通过 |  |
| libctest static lseek_large | 通过 | 通过 |  |
| libctest static malloc_0 | 通过 | 通过 |  |
| libctest static mbc | 通过 | 通过 |  |
| libctest static mbsrtowcs_overflow | 通过 | 通过 |  |
| libctest static memmem_oob | 通过 | 通过 |  |
| libctest static memmem_oob_read | 通过 | 通过 |  |
| libctest static memstream | 通过 | 通过 |  |
| libctest static mkdtemp_failure | 通过 | 通过 |  |
| libctest static mkstemp_failure | 通过 | 通过 |  |
| libctest static pleval | 未见该变体的单项输出 | 未见该变体的单项输出 |  |
| libctest static printf_1e9_oob | 通过 | 通过 |  |
| libctest static printf_fmt_g_round | 通过 | 通过 |  |
| libctest static printf_fmt_g_zeros | 通过 | 通过 |  |
| libctest static printf_fmt_n | 通过 | 通过 |  |
| libctest static pthread_cancel | 通过 | 通过 |  |
| libctest static pthread_cancel_points | 通过 | 通过 |  |
| libctest static pthread_cancel_sem_wait | 通过 | 通过 |  |
| libctest static pthread_cond | 通过 | 通过 |  |
| libctest static pthread_cond_smasher | 通过 | 通过 |  |
| libctest static pthread_condattr_setclock | 通过 | 通过 |  |
| libctest static pthread_exit_cancel | 通过 | 通过 |  |
| libctest static pthread_once_deadlock | 通过 | 通过 |  |
| libctest static pthread_robust_detach | 通过 | 通过 | LA 复测：Pass!；仍有 robust-list BadAddress 日志 |
| libctest static pthread_rwlock_ebusy | 通过 | 通过 |  |
| libctest static pthread_tsd | 通过 | 通过 |  |
| libctest static putenv_doublefree | 通过 | 通过 |  |
| libctest static qsort | 通过 | 通过 |  |
| libctest static random | 通过 | 通过 |  |
| libctest static regex_backref_0 | 通过 | 通过 |  |
| libctest static regex_bracket_icase | 通过 | 通过 |  |
| libctest static regex_ere_backref | 通过 | 通过 |  |
| libctest static regex_escaped_high_byte | 通过 | 通过 |  |
| libctest static regex_negated_range | 通过 | 通过 |  |
| libctest static regexec_nosub | 通过 | 通过 |  |
| libctest static rewind_clear_error | 通过 | 通过 |  |
| libctest static rlimit_open_files | 通过 | 通过 |  |
| libctest static scanf_bytes_consumed | 通过 | 通过 |  |
| libctest static scanf_match_literal_eof | 通过 | 通过 |  |
| libctest static scanf_nullbyte_char | 通过 | 通过 |  |
| libctest static search_hsearch | 通过 | 通过 |  |
| libctest static search_insque | 通过 | 通过 |  |
| libctest static search_lsearch | 通过 | 通过 |  |
| libctest static search_tsearch | 通过 | 通过 |  |
| libctest static setjmp | 通过 | 通过 |  |
| libctest static setvbuf_unget | 通过 | 通过 |  |
| libctest static sigprocmask_internal | 通过 | 通过 |  |
| libctest static snprintf | 通过 | 通过 |  |
| libctest static socket | 通过 | 通过 |  |
| libctest static sscanf | 通过 | 通过 |  |
| libctest static sscanf_eof | 通过 | 通过 |  |
| libctest static sscanf_long | 通过 | 通过 |  |
| libctest static stat | 通过 | 通过 |  |
| libctest static statvfs | 通过 | 通过 |  |
| libctest static strftime | 通过 | 通过 |  |
| libctest static string | 通过 | 通过 |  |
| libctest static string_memcpy | 通过 | 通过 |  |
| libctest static string_memmem | 通过 | 通过 |  |
| libctest static string_memset | 通过 | 通过 |  |
| libctest static string_strchr | 通过 | 通过 |  |
| libctest static string_strcspn | 通过 | 通过 |  |
| libctest static string_strstr | 通过 | 通过 |  |
| libctest static strptime | 通过 | 通过 |  |
| libctest static strtod | 通过 | 通过 |  |
| libctest static strtod_simple | 通过 | 通过 |  |
| libctest static strtof | 通过 | 通过 |  |
| libctest static strtol | 通过 | 通过 |  |
| libctest static strtold | 通过 | 通过 |  |
| libctest static strverscmp | 通过 | 通过 |  |
| libctest static swprintf | 通过 | 通过 |  |
| libctest static syscall_sign_extend | 通过 | 通过 |  |
| libctest static tgmath | 通过 | 通过 |  |
| libctest static time | 通过 | 通过 |  |
| libctest static tls_align | 通过 | 通过 |  |
| libctest static udiv | 通过 | 通过 |  |
| libctest static ungetc | 通过 | 通过 |  |
| libctest static uselocale_0 | 通过 | 通过 |  |
| libctest static utime | 通过 | 通过 |  |
| libctest static wcsncpy_read_overflow | 通过 | 通过 |  |
| libctest static wcsstr | 通过 | 通过 |  |
| libctest static wcsstr_false_negative | 通过 | 通过 |  |
| libctest static wcstol | 通过 | 通过 |  |

## lmbench-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Pipe bandwidth:(MB/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Pipe latency:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Process fork+/bin/sh -c:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Process fork+execve:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Process fork+exit:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Select on 100 fd's:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Signal handler installation:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Signal handler overhead:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple fstat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 缩小检查输出测量；原组未验证 | LA 复测：显式固定标定参数；默认标定未在检查时限内结束 |
| lmbench Simple open/close:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple read:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple stat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple syscall:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 缩小检查输出测量；原组未验证 | LA 复测：显式固定标定参数；默认标定未在检查时限内结束 |
| lmbench Simple write:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench bw_file_rd io_only | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench bw_file_rd open2close | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench bw_mmap_rd mmap_only | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench bw_mmap_rd open2close | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 16:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 24:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 2:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 32:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 4:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 64:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 8:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench context switch 96:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 0k create | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 0k remove | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 10k create | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 10k remove | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 1k create | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 1k remove | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 4k create | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench fs latency 4k remove | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench lat_mmap:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |

## lmbench-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Pipe bandwidth:(MB/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Pipe latency:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Process fork+execve:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Process fork+exit:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Select on 100 fd's:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Signal handler installation:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Signal handler overhead:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple fstat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 缩小检查输出测量；原组未验证 | LA 复测：显式固定标定参数；默认标定未在检查时限内结束 |
| lmbench Simple open/close:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple read:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple stat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple syscall:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 缩小检查输出测量；原组未验证 | LA 复测：显式固定标定参数；默认标定未在检查时限内结束 |
| lmbench Simple write:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench bw_file_rd io_only | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench bw_file_rd open2close | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench bw_mmap_rd mmap_only | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench bw_mmap_rd open2close | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 16:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 24:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 2:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 32:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 4:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 64:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 8:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench context switch 96:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 0k create | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 0k remove | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 10k create | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 10k remove | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 1k create | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 1k remove | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 4k create | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench fs latency 4k remove | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench lat_mmap:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |

## LTP flock 定向回归

固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。LA/RV 的 glibc 和 musl 四组中，`flock01/02/03/04/06` 各组分别为 3、3、3、6、4 pass；均无失败或跳过，状态码均为 0。LA 基线 `flock02` 把坏 fd 和无效操作当作成功，`flock04` 的冲突锁也错误成功。双架构独立探针确认：硬链接指向同一把 inode 锁，关闭一个 dup 引用不解锁，最后一次关闭会唤醒阻塞调用，等待可被信号打断（`EINTR`）。

合并前在包含 `close_range` 修复的默认分支上重新验证：LA/RV × glibc/musl 四组均为 `flock01/02/03/04/06` 19 pass、`close_range02` 11 pass，无失败或跳过。固定 Dev Container 从独立输出目录重建竞赛 ELF，QEMU 使用 `-snapshot`，未生成裸内核 `.bin`。

## ltp-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| `clock_getres01` | 44 通过、0 失败 | 修复前 40 通过、4 失败；修复后 44 通过、0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 定向复测。非法时钟 ID 返回 `EINVAL`，包括结果指针为空的变体。 |
| `clock_gettime02` | 10 通过、0 失败 | 修复前 8 通过、2 失败；修复后 10 通过、0 失败 | 非法时钟 ID 返回 `EINVAL`；已支持时钟的无效输出地址仍返回 `EFAULT`。 |
| `clock_nanosleep01` | 12 通过、0 失败、2 跳过 | 修复前 11 通过、1 失败、2 跳过；修复后 12 通过、0 失败、2 跳过 | 线程 CPU 时钟返回 `EOPNOTSUPP`。两个 libc 包装层坏指针子项仍为 `TCONF`，直调 syscall 的坏指针断言通过。 |
| 全量执行状态 | 部分运行；续跑 692/731 个分片进程结束、39 个超时 | 部分运行；续跑 451/571 个分片进程结束、120 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `clock_gettime01` | 16 通过、0 失败 | 修复前准备阶段超时；修复后 16 通过、0 失败 | 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。修复前 LA 双 libc 各在 30 秒后被停止；修复后 `/proc/self/stat` 可报告非零 `utime`，测试进入并完成两种调用变体。 |
| `getitimer01` / `setitimer01` / `getrusage01` / `times01` | 分别 30、18、2、1 通过，0 失败 | 分别 30、18、2、1 通过，0 失败 | 同配置验证计时器读写、到期信号与 CPU 时间调用；未复测 `times03` 或多线程进程的 CPU 时间聚合。 |
| `close_range02` 定向回归 | 11 pass、0 fail、状态码 0 | 11 pass、0 fail、状态码 0 | LA 基线以 `UINT_MAX` 为上下界返回 `EINVAL`，`CLOSE_RANGE_UNSHARE` 后挂起。修复后两者均通过，子任务关闭 fd 不影响共享原表的父任务；单独探针同时验证同进程线程、`exec` 和自身 `pidfd_getfd`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。无 panic 或用例相关内核错误 |
| `clock_nanosleep02` | 7 通过、0 失败 | 7 通过、0 失败 | LA 在固定 Dev Container 及 Debian 12 上均通过，不绑核，覆盖 1 ms 至 1 s 七档原 LTP 阈值。 |
| `nanosleep01` / `nanosleep02` | 分别 7、2 通过，0 失败 | 分别 7、2 通过，0 失败 | 定向检查短时延和信号中断；Debian 另独立复测 LA `nanosleep01`。 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `fchownat01` / `fchownat02` / `fstatat01` / `statx03` | 分别 5、1、6、7 通过，0 失败 | 分别 5、1、6、7 通过，0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。LA 的 `fchownat01`、`fstatat01` 此前各 1 项失败，`statx03` 历史分片有 2 项失败；非法 flags 或保留的 statx 请求位现在返回 `EINVAL`，正常路径及 `AT_SYMLINK_NOFOLLOW` 仍通过。 |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。2026-12-06 特权端口修复回归仍为 7 pass、0 fail。只见启动期 `No vsock device found!` 警告，无 panic |
| `bind02` 定向回归 | 修复前 0 pass、1 fail、case status 1；修复后 1 pass、0 fail、case status 0 | 未运行 | LTP 降为 nobody 后绑定 TCP 463，预期 `EACCES (13)`；修复前 bind 成功，修复后返回 `EACCES`。无准备错误、`TBROK`、`TCONF`、超时或 panic；有启动期 `No vsock device found!`、`No display device found!` 警告；host status 0。当前仅对 effective UID 0 放行特权端口，capability 支持边界见 [`results.md`](results.md)。 |
| `capget01` 定向回归 | 修复前 3 pass、3 fail、状态码 1；修复后 6 pass、0 fail、状态码 0；2026-12-07 再回归 6 pass、0 fail | 未运行 | 基线 capget v1/v2 返回 `EINVAL (22)`，丢弃后 `CAP_NET_RAW` 仍出现在有效集合；修复后 v1/v2/v3 均通过且 `CAP_NET_RAW` 已从有效集合移除。2026-12-07 使用默认分支工作树回归，无失败。 |
| `capget02` 定向回归 | 官方评测提交基线 4 pass、1 fail；默认分支修复工作树 5 pass、0 fail | 未运行 | 基线负 PID 错误返回 `ESRCH (3)`，预期 `EINVAL (22)`；无效 header/data 地址、无效版本和不存在的 PID 均符合预期。修复工作树中全部五项断言通过，负 PID 返回 `EINVAL (22)`、未使用 PID 仍返回 `ESRCH (3)`。 |
| `capset01` 定向回归 | 官方评测提交与默认分支修复工作树均通过（v1/v2/v3 各 1 项） | 未运行 | 两种 libc 的 capability ABI v1、v2、v3 设置断言均通过。 |
| `capset03` 定向回归 | 官方评测提交与默认分支修复工作树均通过（1 项） | 未运行 | 两种 libc 对未授权 inheritable 位的设置均返回预期 `EPERM (1)`。 |
| `capset04` 基线 | 官方评测提交 1 pass、0 fail | 未运行 | glibc 变体通过。musl 变体的额外断言见下表；子进程等待与信号路径由工单 `T-20261207-004` 调查。 |
| `getdents01/02`、`rename01/03/06`、`rmdir01` 定向回归 | 各用例 0 fail、状态码 0；`getdents02` 8 pass、2 skip | 各用例 0 fail、状态码 0；`getdents02` 8 pass、2 skip | LA `getdents02` 修复前 6 pass、2 fail，修复后通过打开的 fd 枚举已删除的 tmpfs 目录返回 `ENOENT`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `statfs03` / `statfs03_64` | 各 1 通过 | 各 1 通过 | 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。LA `statfs03` 修复前错误接受缺少目录搜索权限的路径，修复后返回 `EACCES`。 |
| `fstatfs01` / `fstatfs01_64` / `fstatfs02` / `statfs02` | 分别 2、2、2、6 通过，0 失败 | 分别 2、2、2、6 通过，0 失败 | LA `fstatfs01` 修复前普通文件通过、管道失败；修复后两项通过。另用 LA 探针确认普通文件及目录的 `O_PATH` fd、管道读写端及 `PIPEFS_MAGIC`。 |
| `faccessat201` 定向回归 | 通过（7 pass、0 fail；LTP 状态码 0） | 通过（7 项） | `flags=0`、`AT_EACCESS (512)`、`AT_SYMLINK_NOFOLLOW (256)` 的路径检查断言均通过；无 panic |
| `faccessat202` 定向回归 | 通过（6 pass、0 fail；LTP 状态码 0） | 通过（6 项） | invalid flags/mode 返回 `EINVAL (22)`，invalid address 返回 `EFAULT (14)`，invalid fd 返回 `EBADF (9)`，file fd 返回 `ENOTDIR (20)`，有效 `AT_EACCESS` 权限拒绝返回 `EACCES (13)`；无 panic |
| `ftruncate01`、`ftruncate01_64` 定向回归 | 均 2 pass、0 fail | 均 2 pass、0 fail | 固定 Dev Container，1 GiB、单核、`-snapshot`；每个变体的 LTP 状态码为 0 |
| `ftruncate03`、`ftruncate03_64` 定向回归 | 均 4 pass、0 fail | 均 4 pass、0 fail | LA `ftruncate03` 修复前 1 pass、3 fail；修复后 socket、只读 fd、负长度均为 `EINVAL`，无效 fd 为 `EBADF`。每个变体的 LTP 状态码为 0 |
| `fcntl02` / `fcntl02_64` | 两用例各 6 通过、0 失败 | 修复前各 6 通过、2 失败；修复后各 6 通过、0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 定向复测。LA 原先在下限 10、100 时均返回 4；修复后分别返回 10、100。各用例退出 0。 |
| `fcntl29` / `dup01` | 分别 3、2 通过，0 失败 | 分别 3、2 通过，0 失败 | 同轮验证 `F_DUPFD_CLOEXEC` 设置 `FD_CLOEXEC`，普通 `dup` 通过。 |
| `bpf_map01` 官方版本复测 | 5 pass、4 fail；LTP 状态码 1 | 未运行 | `bpf` syscall 被分派到 `sys_dummy_fd` 并为各命令伪造 fd/成功返回；因此部分创建、更新断言假通过。空 HASH 查询未返回 `ENOENT`，HASH/ARRAY 查询值不符，ARRAY 预分配值非零。 |
| `bpf_prog03` 官方版本复测 | 0 pass、1 fail、1 broken；LTP 状态码 3 | 未运行 | map 命令与 `BPF_PROG_LOAD` 均返回伪造 fd，用例报告“Loaded bad eBPF”；随后 `SO_ATTACH_BPF` 返回 `ENOPROTOOPT (92)` 并中止。BPF verifier 未加载或执行该程序；该结果不证明漏洞可利用或安全通过。 |
| `adjtimex01` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | glibc 路径调用 `clock_adjtime`，musl 路径调用 `adjtimex`；两者在保存当前参数时均返回 `ENOSYS (38)`，未执行调整断言。 |
| `adjtimex02` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 记录状态码 6 | 未运行 | glibc `clock_adjtime`、musl `adjtimex` 均在保存当前参数时返回 `ENOSYS (38)`；权限、无效地址和 tick 范围断言未执行。musl 另有恢复参数警告。 |
| `adjtimex03` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | glibc `clock_adjtime`、musl `adjtimex` 对无效 mode 预期返回 `EINVAL`，实际均返回 `ENOSYS (38)`；泄漏检查未继续。 |

## ltp-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| `clock_getres01` | 44 通过、0 失败 | 修复前 40 通过、4 失败；修复后 44 通过、0 失败 | 与 glibc 同轮同配置。合法时钟仍可读取分辨率，非法 ID 返回 `EINVAL`。 |
| `clock_gettime02` | 10 通过、0 失败 | 修复前 8 通过、2 失败；修复后 10 通过、0 失败 | 非法 ID 和有效 ID 配坏指针分别返回 `EINVAL` 和 `EFAULT`。 |
| `clock_nanosleep01` | 12 通过、0 失败、2 跳过 | 修复前 11 通过、1 失败、2 跳过；修复后 12 通过、0 失败、2 跳过 | 同轮确认 `EOPNOTSUPP`、`EINTR`、直调 syscall 的 `EFAULT`。另外两个 libc 包装层坏指针子项仍为 `TCONF`。 |
| 全量执行状态 | 部分运行；续跑 412/453 个分片进程结束、41 个超时 | 部分运行；续跑 313/379 个分片进程结束、66 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `clock_gettime01` | 16 通过、0 失败 | 修复前准备阶段超时；修复后 16 通过、0 失败 | 与 glibc 同轮同配置；LA 的两个调用变体均完成，无失败或跳过。 |
| `getitimer01` / `setitimer01` / `getrusage01` / `times01` | 分别 30、18、2、1 通过，0 失败 | 分别 30、18、2、1 通过，0 失败 | 同轮定向回归，包含 `SIGALRM`、`SIGVTALRM` 和 `SIGPROF` 的交付。 |
| `close_range02` 定向回归 | 11 pass、0 fail、状态码 0 | 11 pass、0 fail、状态码 0 | LA 基线以 `UINT_MAX` 为上下界返回 `EINVAL`，`CLOSE_RANGE_UNSHARE` 后挂起。修复后两者均通过，子任务关闭 fd 不影响共享原表的父任务；单独探针同时验证同进程线程、`exec` 和自身 `pidfd_getfd`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。另一次运行在 79 pass 后记录 `Test timeouted, sending SIGKILL!`、`TBROK: Test killed! (timeout?)`，1 `TBROK`、状态码 2；隔离复跑和本轮回归通过。超时原因未确认，日志未见 panic 或内核故障 |
| `clock_nanosleep02` | 准备阶段 `TBROK`，未验证计时断言 | 7 通过、0 失败 | LA 在固定 Dev Container 及 Debian 12 上均通过，不绑核，覆盖 1 ms 至 1 s 七档原 LTP 阈值。RV 未改基线同样超时。 |
| `nanosleep01` / `nanosleep02` | 分别 7、2 通过，0 失败 | 分别 7、2 通过，0 失败 | 定向检查短时延和信号中断；Debian 另独立复测 LA `nanosleep01`。 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `fchownat01` / `fchownat02` / `fstatat01` / `statx03` | 分别 5、1、6、7 通过，0 失败 | 分别 5、1、6、7 通过，0 失败 | 与 glibc 同轮同配置。LA 的 `fchownat01`、`fstatat01` 分别从 1 项失败降至 0；其他文件权限和路径用例未纳入本轮。 |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。2026-12-06 特权端口修复回归仍为 7 pass、0 fail。只见启动期 `No vsock device found!` 警告，无 panic |
| `bind02` 定向回归 | 修复前 0 pass、1 fail、case status 1；修复后 1 pass、0 fail、case status 0 | 未运行 | LTP 降为 nobody 后绑定 TCP 463，预期 `EACCES (13)`；修复前 bind 成功，修复后返回 `EACCES`。无准备错误、`TBROK`、`TCONF`、超时或 panic；有启动期 `No vsock device found!`、`No display device found!` 警告；host status 0。当前仅对 effective UID 0 放行特权端口，capability 支持边界见 [`results.md`](results.md)。 |
| `capget01` 定向回归 | 修复前 3 pass、3 fail、状态码 1；修复后 6 pass、0 fail、状态码 0；2026-12-07 再回归 6 pass、0 fail | 未运行 | 基线 capget v1/v2 返回 `EINVAL (22)`，丢弃后 `CAP_NET_RAW` 仍出现在有效集合；修复后 v1/v2/v3 均通过且 `CAP_NET_RAW` 已从有效集合移除。2026-12-07 使用默认分支工作树回归，无失败。 |
| `capget02` 定向回归 | 官方评测提交基线 4 pass、1 fail；默认分支修复工作树 5 pass、0 fail | 未运行 | 基线负 PID 错误返回 `ESRCH (3)`，预期 `EINVAL (22)`；无效 header/data 地址、无效版本和不存在的 PID 均符合预期。修复工作树中全部五项断言通过，负 PID 返回 `EINVAL (22)`、未使用 PID 仍返回 `ESRCH (3)`。 |
| `capset01` 定向回归 | 官方评测提交与默认分支修复工作树均通过（v1/v2/v3 各 1 项） | 未运行 | 两种 libc 的 capability ABI v1、v2、v3 设置断言均通过。 |
| `capset03` 定向回归 | 官方评测提交与默认分支修复工作树均通过（1 项） | 未运行 | 两种 libc 对未授权 inheritable 位的设置均返回预期 `EPERM (1)`。 |
| `capset04` 基线 | 官方评测提交 1 pass、1 fail | 未运行 | 同一次 musl 运行输出 `TFAIL: capset() succeeded` 和 `TPASS: capset() : EPERM (1)`；触发进程与原因未确认，由工单 `T-20261207-004` 调查。 |
| `getdents01/02`、`rename01/03/06`、`rmdir01` 定向回归 | 各用例 0 fail、状态码 0；`getdents02` 12 pass、1 skip | 各用例 0 fail、状态码 0；`getdents02` 8 pass、2 skip | LA `getdents02` 修复前 6 pass、2 fail，修复后通过打开的 fd 枚举已删除的 tmpfs 目录返回 `ENOENT`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `statfs03` / `statfs03_64` | 各 1 通过 | 各 1 通过 | 与 glibc 同轮同配置，LA `statfs03` 修复前 1 项失败；修复后禁访问路径返回 `EACCES`。 |
| `fstatfs01` / `fstatfs01_64` / `fstatfs02` / `statfs02` | 分别 2、2、2、6 通过，0 失败 | 分别 2、2、2、6 通过，0 失败 | LA `fstatfs01` 管道项由失败变为通过。边界覆盖无效 fd 和无效输出指针。 |
| `faccessat201` 定向回归 | 通过（7 pass、0 fail；LTP 状态码 0） | 通过（7 项） | `flags=0`、`AT_EACCESS (512)`、`AT_SYMLINK_NOFOLLOW (256)` 的路径检查断言均通过；无 panic |
| `faccessat202` 定向回归 | 通过（6 pass、0 fail；LTP 状态码 0） | 通过（6 项） | invalid flags/mode 返回 `EINVAL (22)`，invalid address 返回 `EFAULT (14)`，invalid fd 返回 `EBADF (9)`，file fd 返回 `ENOTDIR (20)`，有效 `AT_EACCESS` 权限拒绝返回 `EACCES (13)`；无 panic |
| `ftruncate01`、`ftruncate01_64` 定向回归 | 均 2 pass、0 fail | 均 2 pass、0 fail | 固定 Dev Container，1 GiB、单核、`-snapshot`；每个变体的 LTP 状态码为 0 |
| `ftruncate03`、`ftruncate03_64` 定向回归 | 均 4 pass、0 fail | 均 4 pass、0 fail | LA `ftruncate03` 修复前 1 pass、3 fail；修复后 socket、只读 fd、负长度均为 `EINVAL`，无效 fd 为 `EBADF`。每个变体的 LTP 状态码为 0 |
| `fcntl02` / `fcntl02_64` | 两用例各 6 通过、0 失败 | 修复前各 6 通过、2 失败；修复后各 6 通过、0 失败 | 与 glibc 同轮同配置。LA 最小 fd 10、100 均按请求返回；各用例退出 0。 |
| `fcntl29` / `dup01` | 分别 3、2 通过，0 失败 | 分别 3、2 通过，0 失败 | 同轮验证 `FD_CLOEXEC` 和普通 `dup`。LA 另用独立用户态探针确认空槽复用、软上限、`EINVAL` / `EBADF` / `EMFILE`，未运行其他 `fcntl` 用例。 |
| `bpf_map01` 官方版本复测 | 5 pass、4 fail；LTP 状态码 1 | 未运行 | 与 glibc 结果相同：`sys_dummy_fd` 伪造 BPF 命令成功，造成部分假通过；空 HASH 查询 errno、HASH/ARRAY 数据和 ARRAY 初值断言失败。 |
| `bpf_prog03` 官方版本复测 | 0 pass、1 fail、1 broken；LTP 状态码 3 | 未运行 | 与 glibc 结果相同：伪造 `BPF_PROG_LOAD` 成功后报告加载恶意程序；`SO_ATTACH_BPF` 返回 `ENOPROTOOPT (92)`，程序未由 verifier 加载或执行。 |
| `adjtimex01` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | musl `adjtimex` 返回 `ENOSYS (38)`，保存当前参数时中止，未执行调整断言。 |
| `adjtimex02` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 记录状态码 6 | 未运行 | musl `adjtimex` 在保存当前参数时返回 `ENOSYS (38)`；权限、无效地址和 tick 范围断言未执行，并出现恢复参数警告。 |
| `adjtimex03` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | musl `adjtimex` 对无效 mode 返回 `ENOSYS (38)`，预期 `EINVAL`；泄漏检查未继续。 |

### LTP getrandom 定向回归

固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。LA glibc/musl 的 `getrandom05` 从 1 pass、1 fail 提升至 2 pass、0 fail：无效标志返回 `EINVAL`，不可访问的缓冲区仍返回 `EFAULT`。LA/RV 公共盘的 glibc/musl 共四组，`getrandom01` 至 `getrandom05` 各组分别为 4、4、9、1、2 pass，均无失败或跳过，状态码均为 0。

## lua-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| lua date.lua | 通过 | 通过 |  |
| lua file_io.lua | 通过 | 通过 |  |
| lua max_min.lua | 通过 | 通过 |  |
| lua random.lua | 通过 | 通过 |  |
| lua remove.lua | 通过 | 通过 |  |
| lua round_num.lua | 通过 | 通过 |  |
| lua sin30.lua | 通过 | 通过 |  |
| lua sort.lua | 通过 | 通过 |  |
| lua strings.lua | 通过 | 通过 |  |

## lua-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| lua date.lua | 通过 | 通过 |  |
| lua file_io.lua | 通过 | 通过 |  |
| lua max_min.lua | 通过 | 通过 |  |
| lua random.lua | 通过 | 通过 |  |
| lua remove.lua | 通过 | 通过 |  |
| lua round_num.lua | 通过 | 通过 |  |
| lua sin30.lua | 通过 | 通过 |  |
| lua sort.lua | 通过 | 通过 |  |
| lua strings.lua | 通过 | 通过 |  |

## netperf-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |

## netperf-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 通过 | LA musl 原脚本三轮均报告 success |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |

## 管道原子性定向回归

T-20261209-001：固定 Dev Container、QEMU 10.0.2、1 GiB、双核、`SNAPSHOT=y`，LA/RV musl 管道探针均通过非阻塞短写、并发写、扩容、读端关闭及 guest 状态检查；Linux 对照通过。两架构直接启动 ELF，构建目录无裸 `.bin`。阻塞写和扩容唤醒用例不能证明写者已注册内核等待队列；平台 `test_pipe` 评分差异的根因仍未确认。
