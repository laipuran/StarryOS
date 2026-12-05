# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）本地测试状态

- 模板来源：[希冀平台初赛评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn)；保留其测试点名称、分组和逐项表格结构。
- 本地范围：2026-12-04，RISC-V64 与 LoongArch64，musl/glibc 测试盘；QEMU 10.0.2、1 GiB、单核。LoongArch 竞赛测试直接以完成加载地址修正的 ELF 启动。LA 全量分片首轮因可用内存保护中止，4 并发续跑覆盖 961 个任务（773 个进程结束、188 个超时）；RV LTP 分片续跑覆盖 glibc 731 个（692 结束、39 超时）和 musl 453 个（412 结束、41 超时）。`finished` 仅表示进程结束，不代表测试通过；LTP 明细见下表。测试覆盖和环境说明见[本地测试结果清单](results.md)。
- LA 定向复测：固定 Dev Container、QEMU 10.0.2、单核 1 GiB、公开盘 `pre-20250615`、修正后的竞赛 ELF，启用 `-snapshot`。`20261205-092051-238756` 的 14 个定向分片中，12 个进程结束、2 个超时；未覆盖 LA 全量。下文标为复测的项目使用新证据，其余保留原记录。
- LA futex 复测：11 个定向探针在 LA、RV 均通过，覆盖相对超时、单调和实时时钟的绝对截止时间、参数错误、超时清队列、bitset/requeue 以及 robust mutex owner death（含 pending）。LA glibc 的 `pthread_condattr_setclock` 和 `pthread_robust_detach` 在小型私有镜像中静态、动态变体均报告 `Pass!`；完整公开 glibc 脚本未重跑。LA 公开 musl libctest 重跑确认 217 条 `Pass!`。串口日志：`target/la-diagnostics/glibc-probe/`。
- LA 公开盘组合复测：VFAT 后端、LA 双盘启动和启动修复合用时，两种 libc 的 basic `test_mount` / `test_umount` 均成功，VFAT 标记在卸载后不可见；RV 定向结果相同。权限修复和 LA 启动修复合用时，LA 两种 libc 的 `access01` 各 199 个通过断言、0 失败。串口日志：VFAT 工作树 `target/la-vfat/la-composed-basic.log`，权限工作树 `target/la-access/{musl,glibc}.log`。
- 网络锁顺序修复后，未经改动的 LA 公开盘 musl netperf 三轮均为五项 `success`，glibc 一轮五项 `success`；RV musl 同样五项 `success`。LA 双 libc iperf 各六项 `success`。日志：`target/la-diagnostics/net-fixed/`。
- LA glibc 补充依赖复测：以待测公开盘生成独立镜像，保持原盘未写入；C.UTF-8 和 LA `libgcc_s.so.1` 补齐后，`mbc` 两变体、动态 `fgetwc_buffering`、动态 `pthread_cancel`、动态 `string_memmem` 共五项显式通过。Linux 上对照运行的是同一 LA ELF，静态 `fgetwc_buffering` 仍段错误。日志：`target/la-diagnostics/glibc-probe/prepared-image.log` 及 `native/linux-la-*.log`。
- LA glibc 对照追加覆盖：动态 `sem_init`、`pthread_exit_cancel` 报告 `Pass!`；同批 8 项运行库行为或超时也在 Linux 上运行同一 LA ELF 时复现。日志：`target/la-diagnostics/glibc-probe/glibc-more-la.log` 与 `native/linux-la-more-*.log`；未据此判定整个 glibc 组通过。
- LA 子进程等待复测：在首次检查和注册之间强制让子进程退出，旧 `waitpid` 等待到 2 秒告警才返回，`waitid` 未返回子进程结果。注册后重新检查，两者都在注入的 240 ms 等待后立即返回状态；正常路径的同系列探针在 LA 和 RV 均通过。
- LA 信号等待复测：将发送时刻固定在首次检查和注册之间，旧 `rt_sigsuspend` 在 `SIGUSR1` 已待处理时仍停在系统调用内；修复后，`sigsuspend`、`sigtimedwait` 收到目标信号及收到未等待信号导致 `EINTR` 均在约 242 ms 返回，超时返回 `EAGAIN`；探针也检查处理函数收到正确的信号编号、原屏蔽字恢复。日志：`target/la-diagnostics/wait/signal-injected-*.log`。
- 最终 LA 公开盘复测：并发 2、分片上限 28 秒、QEMU 加载 ELF 并启用 `-snapshot`；双 libc 各五项 Netperf `success`，每种 libc 的 `open10`、`fs_bind08.sh`、`fs_bind09.sh` 分别通过 9、29、40 个断言、0 失败。日志：`target/la-diagnostics/final-shards/20261205-144501-063712/`；未据此判定全部 LTP 通过。
- 本文件只记录本地逐项执行状态，不填写平台成绩或本地分值。性能测试行只说明是否有输出/组结束，不按性能公式计分。原始表未提供 glibc libctest 单项表格，因此不补造其逐项行。
- 状态口径：`通过` 仅用于官方检查器断言或测试脚本明确报告 `success`/`Pass!`；`失败` 仅用于明确断言失败或日志 `fail`；`已结束` 只表示测试组结束，不代表断言通过；`无法判定` 与 `未运行` 分开记录。分片任务 `finished` 仅表示进程结束，不等同测试通过。

## 测试点状态一览

| 测试点 | glibc-LA | glibc-RV | musl-LA | musl-RV |
| --- | --- | --- | --- | --- |
| basic | 复测 mount、umount 通过 | 复测 mount、umount 通过 | 复测 mount、umount 通过 | 复测 mount、umount 通过 |
| busybox | 复测结束，55 条 success | 部分完成/存在无法判定项 | 复测结束，55 条 success | 逐项结果见下表；`kill 10` 无法判定 |
| cyclictest | 四项通过 | 已运行；逐项状态见下表 | 四项失败：盘内 libc 的调度接口返回 ENOSYS | 已运行；逐项状态见下表 |
| iozone | 缩小规模写读完成；未复测赛题四进程配置 | 已运行；逐项状态见下表 | 缩小规模写读完成；未复测赛题四进程配置 | 已运行；逐项状态见下表 |
| iperf | 复测六项通过 | 已运行；逐项状态见下表 | 复测六项通过 | 已运行；逐项状态见下表 |
| libcbench | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 |
| libctest | futex 相关用例和补充运行库后的五项定向通过；公开盘完整 glibc 组未重跑 | 有明确 FAIL 记录；见 libctest-glibc RV 日志 | 217 项均报告 Pass! | 部分完成/存在无法判定项 |
| lmbench | 默认自动标定缩小检查超时；显式 `ENOUGH=10000` 的 `null`、`read` 有测量输出 | 已运行；逐项状态见下表 | 默认自动标定缩小检查超时；显式 `ENOUGH=10000` 的 `null`、`read` 有测量输出 | 已运行；逐项状态见下表 |
| ltp | 定向复测见 LTP 明细；全量仍只部分运行 | 续跑 731 个分片：692 个进程结束、39 个超时 | 定向复测见 LTP 明细；全量仍只部分运行 | 续跑 453 个分片：412 个进程结束、41 个超时 |
| lua | 逐项日志均报告通过 | 逐项日志均报告通过 | 逐项日志均报告通过 | 逐项日志均报告通过 |
| netperf | 复测五项通过；有 enable_enobufs 提示 | 已运行；逐项状态见下表 | 原脚本三轮五项均通过；有 enable_enobufs 提示 | 复测五项通过 |

## basic-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_chdir | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_clone | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_close | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_dup | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_dup2 | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_execve | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_exit | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_fork | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_fstat | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getcwd | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getdents | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getpid | 通过 | 通过 | LA 复测：getpid success. |
| test_getppid | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_gettimeofday | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mkdir | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mmap | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mount | 通过 | 通过 | 两架构均显式报告 `mount return: 0` 和 `umount return: 0` |
| test_munmap | 通过 | 已输出用例日志（未重跑官方检查器） | munmap return: 0 |
| test_open | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_openat | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_pipe | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_read | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_sleep | 通过 | 通过 | LA 复测：sleep success. |
| test_times | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_umount | 通过 | 通过 | 两架构均显式报告 `umount success.`，卸载后 VFAT 标记不可见 |
| test_uname | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_unlink | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_wait | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_waitpid | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_write | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_yield | 通过 | 已输出用例日志（未重跑官方检查器） |  |

## basic-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_chdir | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_clone | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_close | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_dup | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_dup2 | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_execve | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_exit | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_fork | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_fstat | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getcwd | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getdents | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_getpid | 通过 | 通过 | LA 复测：getpid success. |
| test_getppid | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_gettimeofday | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mkdir | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mmap | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_mount | 通过 | 通过 | 两架构均显式报告 `mount return: 0` 和 `umount return: 0` |
| test_munmap | 通过 | 已输出用例日志（未重跑官方检查器） | munmap return: 0 |
| test_open | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_openat | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_pipe | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_read | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_sleep | 通过 | 通过 | LA 复测：sleep success. |
| test_times | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_umount | 通过 | 通过 | 两架构均显式报告 `umount success.`，卸载后 VFAT 标记不可见 |
| test_uname | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_unlink | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_wait | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_waitpid | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_write | 通过 | 已输出用例日志（未重跑官方检查器） |  |
| test_yield | 通过 | 已输出用例日志（未重跑官方检查器） |  |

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

## ltp-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| 全量执行状态 | 部分运行；续跑 692/731 个分片进程结束、39 个超时 | 部分运行；续跑 451/571 个分片进程结束、120 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `open10` 定向复测 | 未重跑 | 通过 | 9 个通过断言，0 个失败 |
| `access01` 定向复测 | 未重跑 | 通过 | 权限修复组合验证：199 个通过断言、0 个失败 |
| `fs_bind08.sh` 定向复测 | 未重跑 | 通过 | 29 个通过断言、0 个失败；串口 `target/la-diagnostics/bind/glibc-fs_bind08-final.log` |
| `fs_bind09.sh` 定向复测 | 未重跑 | 通过 | 40 个通过断言、0 个失败；串口 `target/la-diagnostics/wait/la-glibc-fs_bind09.sh-final.log` |

## ltp-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| 全量执行状态 | 部分运行；续跑 412/453 个分片进程结束、41 个超时 | 部分运行；续跑 313/379 个分片进程结束、66 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `open10` 定向复测 | 未重跑 | 通过 | 9 个通过断言，0 个失败 |
| `access01` 定向复测 | 未重跑 | 通过 | 权限修复组合验证：199 个通过断言、0 个失败 |
| `fs_bind08.sh` 定向复测 | 未重跑 | 通过 | 29 个通过断言、0 个失败；串口 `target/la-diagnostics/bind/musl-fs_bind08-final.log` |
| `fs_bind09.sh` 定向复测 | 未重跑 | 通过 | 40 个通过断言、0 个失败；串口 `target/la-diagnostics/wait/la-musl-bind.log` |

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
