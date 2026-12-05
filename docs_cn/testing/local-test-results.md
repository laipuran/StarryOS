# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）本地测试状态

- 模板来源：[希冀平台初赛评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn)；保留其测试点名称、分组和逐项表格结构。
- 全量与分片基线：2026-12-04，RISC-V64 与 LoongArch64，musl/glibc 测试盘；QEMU 10.0.2、1 GiB、单核。LoongArch 竞赛测试直接以完成加载地址修正的 ELF 启动。LA 全量分片首轮因可用内存保护中止，4 并发续跑覆盖 961 个任务（773 个进程结束、188 个超时）；RV LTP 分片续跑覆盖 glibc 731 个（692 结束、39 超时）和 musl 453 个（412 结束、41 超时）。2026-12-05 在固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`SNAPSHOT=y` 下补跑 RV LTP 代表用例及 `faccessat2` 边界用例，逐项结果见下表。`finished` 仅表示进程结束，不代表测试通过；全量覆盖和环境说明见[本地测试结果清单](results.md)。
- 2026-12-05 RV 定向命令：`just container env MEM=1G SMP=1 SNAPSHOT=y QEMU_ARGS= just test rv ltp:access01 ltp:accept03 ltp:bind01 ltp:capget01`；补充边界回归：`just container env MEM=1G SMP=1 SNAPSHOT=y QEMU_ARGS= just test rv ltp:access01 ltp:faccessat201 ltp:faccessat202`。每个过滤用例分别运行 musl 与 glibc。
- 2026-12-05 追加 RV `basic_testcode.sh` 定向复测：使用固定 Dev Container、1 GiB、单核、`-snapshot`，临时构造 MBR/FAT16 `vda` 并将原 EXT4 测试盘置于 `vdb`。glibc、musl 的 mount/umount 均通过；独立检查确认挂载后可读到 VFAT 标记、卸载后标记不可见。
- 2026-12-06 验证本地检查隔离：固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`；RV `basic_testcode.sh` 及 `musl:basic_testcode.sh` 均退出 0。musl/glibc 的 basic 测试组 mount/umount 均报告成功；独立脚本确认 VFAT 标记可读且卸载后不可见。启动器通过 `debugfs` 修改测试盘临时副本，原始公开测试盘不变；检查代码未编入评测 ELF。
- 2026-12-05 追加 LA `basic_testcode.sh` 定向复测：固定 Dev Container、1 GiB、单核、`-snapshot`，命令退出码为 0；glibc、musl 测试组均结束，但逐项日志仅见 `Testing ...`，未见断言、返回值或明确成功输出，因此 LA basic 单项及 mount/umount 仍无法判定。guest 明确跳过 RV 专用 VFAT 集成检查，本轮不构成 LA VFAT 验证。串口日志：`/tmp/opencode/T-20261205-002/la-basic-final.log`。
- 本轮 RV 验证范围为 glibc、musl basic 的 mount/umount 及独立 VFAT 标记可见性检查；`scripts/run-contest.sh` 的 QEMU 信号中断清理路径未单独注入信号验证，仍属未验证范围。
- 本文件只记录本地逐项执行状态，不填写平台成绩或本地分值。性能测试行只说明是否有输出/组结束，不按性能公式计分。原始表未提供 glibc libctest 单项表格，因此不补造其逐项行。
- 状态口径：`通过` 仅用于官方检查器断言或测试脚本明确报告 `success`/`Pass!`；`失败` 仅用于明确断言失败或日志 `fail`；`已结束` 只表示测试组结束，不代表断言通过；`无法判定` 与 `未运行` 分开记录。分片任务 `finished` 仅表示进程结束，不等同测试通过。

## 测试点状态一览

| 测试点 | glibc-LA | glibc-RV | musl-LA | musl-RV |
| --- | --- | --- | --- | --- |
| basic | 测试组已结束；缺少断言输出，无法判定 | mount、umount 均通过 | 测试组已结束；缺少断言输出，无法判定 | mount、umount 均通过 |
| busybox | 逐项结果见下表；测试组结束 | 部分完成/存在无法判定项 | 部分完成；整组超时，逐项结果见下表 | 逐项结果见下表；`kill 10` 无法判定 |
| cyclictest | 存在明确失败 | 已运行；逐项状态见下表 | 存在明确失败 | 已运行；逐项状态见下表 |
| iozone | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 |
| iperf | glibc 六项均通过；musl 部分完成 | 已运行；逐项状态见下表 | BASIC_TCP/UDP 通过，其余项未结束 | 已运行；逐项状态见下表 |
| libcbench | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 |
| libctest | 部分运行；有明确 FAIL，后续超时；无原始 glibc 逐项表 | 有明确 FAIL 记录；见 libctest-glibc RV 日志 | 测试组已结束；存在明确 FAIL | 部分完成/存在无法判定项 |
| lmbench | 已启动但测试组超时 | 已运行；逐项状态见下表 | 已启动但测试组超时 | 已运行；逐项状态见下表 |
| ltp | 续跑 571 个分片：451 个进程结束、120 个超时；首轮触发内存保护 | 续跑 731 个分片：692 个进程结束、39 个超时；另有 12-05 定向结果见下表 | 续跑 379 个分片：313 个进程结束、66 个超时；首轮触发内存保护 | 续跑 453 个分片：412 个进程结束、41 个超时；另有 12-05 定向结果见下表 |
| lua | 逐项日志均报告通过 | 逐项日志均报告通过 | 逐项日志均报告通过 | 逐项日志均报告通过 |
| netperf | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 |

## basic-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_chdir | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_clone | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_close | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_dup | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_dup2 | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_execve | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_exit | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_fork | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_fstat | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getcwd | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getdents | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getpid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getppid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_gettimeofday | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mkdir | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mmap | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mount | 通过 | 无法判定（测试组已结束，但无断言输出） | RV：glibc、musl 均 `mount return: 0`；VFAT 标记可读。LA 本轮仅见 `Testing mount`，无返回值或断言输出 |
| test_munmap | 通过 | 无法判定（测试组已结束，但无断言输出） | munmap return: 0 |
| test_open | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_openat | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_pipe | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_read | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_sleep | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_times | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_umount | 通过 | 无法判定（测试组已结束，但无断言输出） | RV：glibc、musl 均报告卸载成功；额外检查确认卸载后 VFAT 标记不可见。LA 本轮仅见 `Testing umount`，无返回值或断言输出 |
| test_uname | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_unlink | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_wait | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_waitpid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_write | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_yield | 通过 | 无法判定（测试组已结束，但无断言输出） |  |

## basic-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| test_brk | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_chdir | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_clone | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_close | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_dup | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_dup2 | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_execve | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_exit | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_fork | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_fstat | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getcwd | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getdents | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getpid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_getppid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_gettimeofday | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mkdir | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mmap | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_mount | 通过 | 无法判定（测试组已结束，但无断言输出） | RV：glibc、musl 均 `mount return: 0`；VFAT 标记可读。LA 本轮仅见 `Testing mount`，无返回值或断言输出 |
| test_munmap | 通过 | 无法判定（测试组已结束，但无断言输出） | munmap return: 0 |
| test_open | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_openat | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_pipe | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_read | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_sleep | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_times | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_umount | 通过 | 无法判定（测试组已结束，但无断言输出） | RV：glibc、musl 均报告卸载成功；额外检查确认卸载后 VFAT 标记不可见。LA 本轮仅见 `Testing umount`，无返回值或断言输出 |
| test_uname | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_unlink | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_wait | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_waitpid | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_write | 通过 | 无法判定（测试组已结束，但无断言输出） |  |
| test_yield | 通过 | 无法判定（测试组已结束，但无断言输出） |  |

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
| busybox printf "abcn" | 通过 | 无法判定（未见同名测试点的 success/fail 行） | RV：musl 与 glibc 日志均报告该命令 success |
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
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest NO_STRESS_P1 end: fail |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest NO_STRESS_P8 end: fail |
| cyclictest STRESS_P1 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest STRESS_P1 end: fail |
| cyclictest STRESS_P8 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest STRESS_P8 end: fail |

## cyclictest-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest NO_STRESS_P1 end: fail |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest NO_STRESS_P8 end: fail |
| cyclictest STRESS_P1 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest STRESS_P1 end: fail |
| cyclictest STRESS_P8 (microseconds) | 通过 | 失败（日志标记 fail） | LA：cyclictest STRESS_P8 end: fail |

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

LA：本次 ELF 运行中各测量子进程均报告 `Segmentation fault`；组结束不表示测量通过。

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

LA：本次 ELF 运行中各测量子进程均报告 `Segmentation fault`；组结束不表示测量通过。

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
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 已启动但未见该项结束标记 |  |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 已启动但未见该项结束标记 |  |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 已启动但未见该项结束标记 |  |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 已启动但未见该项结束标记 |  |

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

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libctest dynamic argv | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic basename | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic clocale_mbfuncs | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic clock_gettime | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic crypt | 未见该变体的单项输出 | 未见该变体的单项输出 |  |
| libctest dynamic daemon_failure | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic dirname | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic dlopen | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic dn_expand_empty | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic dn_expand_ptr_0 | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic env | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fdopen | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fflush_exit | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fgets_eof | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fgetwc_buffering | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fnmatch | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fpclassify_invalid_ld80 | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fscanf | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic ftello_unflushed_append | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic fwscanf | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic getpwnam_r_crash | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic getpwnam_r_errno | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic iconv_open | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic iconv_roundtrips | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic inet_ntop_v4mapped | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic inet_pton | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic inet_pton_empty_last_field | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic iswspace_null | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic lrand48_signextend | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic lseek_large | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic malloc_0 | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic mbc | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic mbsrtowcs_overflow | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic memmem_oob | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic memmem_oob_read | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic memstream | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic mkdtemp_failure | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic mkstemp_failure | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic printf_1e9_oob | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic printf_fmt_g_round | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic printf_fmt_g_zeros | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic printf_fmt_n | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_cancel | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_cancel_points | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_cond | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_cond_smasher | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_condattr_setclock | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_exit_cancel | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_once_deadlock | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_robust_detach | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_rwlock_ebusy | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic pthread_tsd | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic putenv_doublefree | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic qsort | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic random | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regex_backref_0 | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regex_bracket_icase | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regex_ere_backref | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regex_escaped_high_byte | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regex_negated_range | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic regexec_nosub | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic rewind_clear_error | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic rlimit_open_files | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic scanf_bytes_consumed | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic scanf_match_literal_eof | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic scanf_nullbyte_char | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic search_hsearch | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic search_insque | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic search_lsearch | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic search_tsearch | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic sem_init | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic setjmp | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic setvbuf_unget | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic sigprocmask_internal | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic snprintf | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic socket | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic sscanf | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic sscanf_eof | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic sscanf_long | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic stat | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic statvfs | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strftime | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_memcpy | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_memmem | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_memset | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_strchr | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_strcspn | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic string_strstr | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strptime | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strtod | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strtod_simple | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strtof | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strtol | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strtold | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic strverscmp | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic swprintf | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic syscall_sign_extend | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic tgmath | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic time | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic tls_get_new_dtv | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic tls_init | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic tls_local_exec | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic udiv | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic ungetc | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic uselocale_0 | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic utime | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic wcsncpy_read_overflow | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic wcsstr | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic wcsstr_false_negative | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
| libctest dynamic wcstol | 通过 | 失败（本地日志有 FAIL） | LA：FAIL [signal Segmentation fault] |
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
| libctest static pthread_cond | 通过 | 有 Pass! 记录；后续运行未结束 | LA：Pass!；另一次运行未结束 |
| libctest static pthread_cond_smasher | 通过 | 通过 |  |
| libctest static pthread_condattr_setclock | 通过 | 有 Pass! 记录；后续运行未结束 | LA：Pass!；另一次运行未结束 |
| libctest static pthread_exit_cancel | 通过 | 通过 |  |
| libctest static pthread_once_deadlock | 通过 | 通过 |  |
| libctest static pthread_robust_detach | 通过 | 通过 |  |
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
| lmbench Simple fstat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple open/close:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple read:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple stat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 |  |
| lmbench Simple syscall:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已输出一次测量值；测试组超时，不作评分 | LA：日志输出 `0.8424 microseconds` 后未见组结束标记 |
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
| lmbench Simple fstat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple open/close:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple read:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple stat:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
| lmbench Simple syscall:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 已启动但测试组未结束（单项状态无法判定） | LA：停在 latency measurements，未见测试组结束标记 |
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
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。无 panic 或用例相关内核错误 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。只见启动期 `No vsock device found!` 警告，无 panic |
| `capget01` 定向回归 | 修复前 3 pass、3 fail、状态码 1；修复后 6 pass、0 fail、状态码 0 | 未运行 | 基线 capget v1/v2 返回 `EINVAL (22)`，丢弃后 `CAP_NET_RAW` 仍出现在有效集合；修复后 v1/v2/v3 均通过且 `CAP_NET_RAW` 已从有效集合移除。无用例相关内核错误或 panic |
| `faccessat201` 定向回归 | 通过（7 pass、0 fail；LTP 状态码 0） | 未运行 | `flags=0`、`AT_EACCESS (512)`、`AT_SYMLINK_NOFOLLOW (256)` 的路径检查断言均通过；无 panic |
| `faccessat202` 定向回归 | 通过（6 pass、0 fail；LTP 状态码 0） | 未运行 | invalid flags/mode 返回 `EINVAL (22)`，invalid address 返回 `EFAULT (14)`，invalid fd 返回 `EBADF (9)`，file fd 返回 `ENOTDIR (20)`，有效 `AT_EACCESS` 权限拒绝返回 `EACCES (13)`；无 panic |

## ltp-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| 全量执行状态 | 部分运行；续跑 412/453 个分片进程结束、41 个超时 | 部分运行；续跑 313/379 个分片进程结束、66 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。另一次运行在 79 pass 后记录 `Test timeouted, sending SIGKILL!`、`TBROK: Test killed! (timeout?)`，1 `TBROK`、状态码 2；隔离复跑和本轮回归通过。超时原因未确认，日志未见 panic 或内核故障 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。只见启动期 `No vsock device found!` 警告，无 panic |
| `capget01` 定向回归 | 修复前 3 pass、3 fail、状态码 1；修复后 6 pass、0 fail、状态码 0 | 未运行 | 基线 capget v1/v2 返回 `EINVAL (22)`，丢弃后 `CAP_NET_RAW` 仍出现在有效集合；修复后 v1/v2/v3 均通过且 `CAP_NET_RAW` 已从有效集合移除。无用例相关内核错误或 panic |
| `faccessat201` 定向回归 | 通过（7 pass、0 fail；LTP 状态码 0） | 未运行 | `flags=0`、`AT_EACCESS (512)`、`AT_SYMLINK_NOFOLLOW (256)` 的路径检查断言均通过；无 panic |
| `faccessat202` 定向回归 | 通过（6 pass、0 fail；LTP 状态码 0） | 未运行 | invalid flags/mode 返回 `EINVAL (22)`，invalid address 返回 `EFAULT (14)`，invalid fd 返回 `EBADF (9)`，file fd 返回 `ENOTDIR (20)`，有效 `AT_EACCESS` 权限拒绝返回 `EACCES (13)`；无 panic |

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
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_CRR end: fail |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_RR end: fail |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_STREAM end: fail |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf UDP_RR end: fail |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf UDP_STREAM end: fail |

## netperf-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_CRR end: fail |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_RR end: fail |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 失败（日志标记 fail） | LA：netperf TCP_STREAM end: fail |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf UDP_RR end: fail |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 失败（日志标记 fail） | LA：netperf UDP_STREAM end: fail |
