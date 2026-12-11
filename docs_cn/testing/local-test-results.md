# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）本地测试状态

| 范围 | 环境与边界 |
| --- | --- |
| 本地测试 | RV64 / LA64 公开测试盘、QEMU 10.0.2、1 GiB、单核；具体用例的版本、快照和并发条件见对应结果。与线上平台分数分开记录。 |

## 测试点状态一览

| 测试点 | glibc-LA | glibc-RV | musl-LA | musl-RV |
| --- | --- | --- | --- | --- |
| basic | 本地集成（含 VFAT）60/102；合入前 56/102；实际挂载、卸载成功 | mount、umount 均通过；VFAT 标记可见性检查通过 | 本地集成（含 VFAT）60/102；合入前 56/102；实际挂载、卸载成功 | mount、umount 均通过；VFAT 标记可见性检查通过 |
| busybox | 54/55；未见 `busybox kill 10` 同名结果行 | 部分完成 | 54/55；未见 `busybox kill 10` 同名结果行 | 逐项见下表 |
| cyclictest | 四项均报告 success | 已运行；逐项状态见下表 | 四项失败；公开盘 musl 包装函数返回 `ENOSYS` | 已运行；逐项状态见下表 |
| iozone | 测试组结束，但测量子进程报告 Segmentation fault；两进程小配置复测无段错误，未复测赛题四进程配置 | 已运行；逐项状态见下表 | 测试组结束，但测量子进程报告 Segmentation fault；两进程小配置复测无段错误，未复测赛题四进程配置 | 已运行；逐项状态见下表 |
| iperf | 六项报告 success | 已运行；逐项状态见下表 | 六项报告 success | 已运行；逐项状态见下表 |
| libcbench | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 |
| libctest | 177/220 | 有明确 FAIL 记录 | 215/220；复测输出 217 个 `Pass!`，两个 `pthread_robust_detach` 变体伴随 `BadAddress` | 部分完成 |
| lmbench | 已启动但测试组超时 | 已运行；逐项状态见下表 | 已启动但测试组超时 | 已运行；逐项状态见下表 |
| ltp | 本地最多 5 路并行：454 TFAIL、992 TCONF、147 未完成 | 定向结果见下表 | 本地最多 5 路并行：465 TFAIL、1005 TCONF、105 未完成 | 定向结果见下表 |
| lua | 9/9 | 通过 | 9/9 | 通过 |
| netperf | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 | `enable_enobufs` 初始化失败提示；各测试段均报告 success | 已运行；逐项状态见下表 |
| UnixBench | 未重跑完整组；公开盘缺 `/glibc/sort.src` | 未说明 | 脚本报告缺 `sort.src`；公开盘缺 `/musl/sort.src`，未重跑完整组 | 未说明 |


## 测试样例明细

### basic-glibc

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


### basic-musl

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


### busybox-glibc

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


### busybox-musl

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


### cyclictest-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest STRESS_P1 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |
| cyclictest STRESS_P8 (microseconds) | 通过 | 通过 | LA glibc 复测报告 success |


### cyclictest-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest NO_STRESS_P8 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest STRESS_P1 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |
| cyclictest STRESS_P8 (microseconds) | 通过 | 失败 | 盘内 musl 调度接口返回 ENOSYS |


### iozone-glibc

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


### iozone-musl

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


### iperf-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf BASIC_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 通过 | LA：日志标记 success |


### iperf-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 通过 | 通过 |  |
| iperf BASIC_UDP (Mbits/sec) | 通过 | 通过 |  |
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |


### libcbench-glibc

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


### libcbench-musl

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


### libctest-musl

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


### lmbench-glibc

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


### lmbench-musl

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


### ltp-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| `recv01` / `recvfrom01` / `sendto01` | 分别 3 通过 2 失败、3 通过 4 失败、4 通过 6 失败 | 分别 3 通过 2 失败、3 通过 4 失败、4 通过 6 失败 | 基线三个用例均在 TCP connect `0.0.0.0` 时 TBROK；按绑定源或默认 loopback 规范化后继续执行，后续 flags、地址参数与错误码断言仍失败。双 libc、LTP 20240524，固定容器、单核 1 GiB、快照。 |
| `connect01` / `connect02` / `bind01` | 7 通过 / 最终候选未复测 / 7 通过 | 7 通过 / 最终候选未复测 / 7 通过 | `connect02` 在上一版候选因 IPv6 socket 不支持而 TCONF，最终候选未复测。 |
| `clock_getres01` | 44 通过、0 失败 | 修复前 40 通过、4 失败；修复后 44 通过、0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 定向复测。非法时钟 ID 返回 `EINVAL`，包括结果指针为空的变体。 |
| `clock_gettime02` | 10 通过、0 失败 | 修复前 8 通过、2 失败；修复后 10 通过、0 失败 | 非法时钟 ID 返回 `EINVAL`；已支持时钟的无效输出地址仍返回 `EFAULT`。 |
| `clock_nanosleep01` | 12 通过、0 失败、2 跳过 | 修复前 11 通过、1 失败、2 跳过；修复后 12 通过、0 失败、2 跳过 | 线程 CPU 时钟返回 `EOPNOTSUPP`。两个 libc 包装层坏指针子项仍为 `TCONF`，直调 syscall 的坏指针断言通过。 |
| 全量执行状态 | 部分运行；续跑 692/731 个分片进程结束、39 个超时 | 部分运行；续跑 451/571 个分片进程结束、120 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `clock_gettime01` | 16 通过、0 失败 | 修复前准备阶段超时；修复后 16 通过、0 失败 | 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。修复前 LA 双 libc 各在 30 秒后被停止；修复后 `/proc/self/stat` 可报告非零 `utime`，测试进入并完成两种调用变体。 |
| `getitimer01` / `setitimer01` / `getrusage01` / `times01` | 分别 30、18、2、1 通过，0 失败 | 分别 30、18、2、1 通过，0 失败 | 同配置验证计时器读写、到期信号与 CPU 时间调用；未复测 `times03` 或多线程进程的 CPU 时间聚合。 |
| `close_range02` 定向回归 | 11 pass、0 fail、状态码 0 | 11 pass、0 fail、状态码 0 | LA 基线以 `UINT_MAX` 为上下界返回 `EINVAL`，`CLOSE_RANGE_UNSHARE` 后挂起。修复后两者均通过，子任务关闭 fd 不影响共享原表的父任务；单独探针同时验证同进程线程、`exec` 和自身 `pidfd_getfd`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。无 panic 或用例相关内核错误 |
| `clock_nanosleep02` | 7 通过、0 失败 | 7 通过、0 失败 | LA 在固定 Dev Container 及 Debian 12 上均通过，不绑核，覆盖 1 ms 至 1 s 七档原 LTP 阈值；未复测线上平台。此前基线自由调度存在失败，固定 CPU 可改善，不能据此推断线上表现。 |
| `nanosleep01` / `nanosleep02` | 分别 7、2 通过，0 失败 | 分别 7、2 通过，0 失败 | 定向检查短时延和信号中断；Debian 另独立复测 LA `nanosleep01`，未复测线上平台。此前基线短睡眠单路亦有失败。 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `fchownat01` / `fchownat02` / `fstatat01` / `statx03` | 分别 5、1、6、7 通过，0 失败 | 分别 5、1、6、7 通过，0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot`。LA 的 `fchownat01`、`fstatat01` 此前各 1 项失败，`statx03` 历史分片有 2 项失败；非法 flags 或保留的 statx 请求位现在返回 `EINVAL`，正常路径及 `AT_SYMLINK_NOFOLLOW` 仍通过。 |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。2026-12-06 特权端口修复回归仍为 7 pass、0 fail。只见启动期 `No vsock device found!` 警告，无 panic |
| `bind02` 定向回归 | 修复前 0 pass、1 fail、case status 1；修复后 1 pass、0 fail、case status 0 | 未运行 | LTP 降为 nobody 后绑定 TCP 463，预期 `EACCES (13)`；修复前 bind 成功，修复后返回 `EACCES`。无准备错误、`TBROK`、`TCONF`、超时或 panic；有启动期 `No vsock device found!`、`No display device found!` 警告；host status 0。当前仅对 effective UID 0 放行特权端口，capability 支持边界见 [`results.md`](results.md)。 |
| `bind04` UNIX pathname stream | pathname TPASS；seqpacket TCONF | pathname TPASS；seqpacket TCONF | seqpacket 为 `ESOCKTNOSUPPORT`；仅 pathname stream 通信通过。 |
| `bind05` UNIX pathname/abstract datagram | pathname/abstract 均 TPASS；后续 IPv4 UDP TBROK | pathname TPASS；同 VM 随 musl 运行 abstract 返回 EADDRINUSE；独立新 VM pathname/abstract 均 TPASS，后续 IPv4 UDP TBROK | IPv4 loop UDP 服务端 `read()` 返回 `ENOTCONN`；由 T-20261208-005 跟踪。 |
| `flock01/02/03/04/06` | 分别 3、3、3、6、4 pass；0 fail、0 skip | 分别 3、3、3、6、4 pass；0 fail、0 skip | 双 libc，固定 Dev Container、QEMU 10.0.2、1 GiB、单核、快照；合并前含 `close_range` 修复的默认分支复测共 19 pass，状态码 0。LA 基线 `flock02`、`flock04` 有错误成功。 |
| `getrandom01/02/03/04/05` | 分别 4、4、9、1、2 pass；0 fail、0 skip | 分别 4、4、9、1、2 pass；0 fail、0 skip | 双 libc、公开盘，固定 Dev Container、QEMU 10.0.2、1 GiB、单核、快照，状态码 0；LA `getrandom05` 修复前 1 pass、1 fail，修复后无效标志 `EINVAL`、不可访问缓冲区 `EFAULT`。 |
| `close_range01` | 4 TPASS | 4 TPASS | 双 libc 原版 LTP，固定 Dev Container、快照直接加载竞赛 ELF；tmpfs 四种 fd 操作，0 失败或中断；LA 基线 taint 前置检查 `ENOENT` / `TBROK`，未覆盖断言；新节点不覆盖 Linux 全部 taint 类型。 |
| `getpgid01` / `gettid01` / `clone01` / `pidfd_open01` | 分别 8、2、2、1 TPASS | 分别 8、2、2、1 TPASS | 双 libc，固定 Dev Container、快照；LA `getpgid01` 基线 6 TPASS、1 TFAIL、1 TBROK（`/proc/1/stat` 不存在）；RV glibc `clone01` 首轮用例开始前超时，单路重测通过。 |
| `tgkill01` / `set_tid_address01` | 未在该 PID/TID 回归中复测 | 各 1 TPASS，无失败或中断 | 双 libc，固定 Dev Container、快照；另在进程组回归中两架构 `tgkill01` 分片结束且无 TFAIL、TBROK、TCONF。 |
| `waitpid01` / `waitpid03` / `waitid01` / `waitid02` | 未在该轮复测 | 分别 126、2、5、1 通过；`waitpid01` 另 2 跳过（core dump 限制） | 双 libc，固定 Dev Container、单路绑定容器 CPU 0、竞赛 ELF 和原盘快照；该轮未复现间歇 `waitpid EINTR`。 |
| `close_range02` / `futex_wait01` 等待回归 | 未在该轮复测 | 分别 11、4 通过 | 双 libc，同轮单路绑 CPU 0；未复现间歇 `waitpid EINTR`，未修改等待实现。 |
| `pidfd_open03` | 通过 | 通过 | 双 libc；RV musl 首轮超时，单路重测通过。 |
| `setpgid01` / `getsid01` / `getpgid01` / `tgkill01` | 分片结束，无 TFAIL、TBROK、TCONF | 分片结束，无 TFAIL、TBROK、TCONF | 双 libc 进程组回归；固定 Dev Container，双架构竞赛 ELF 和快照。 |
| `setpgid02` / `execve01` / `futex_wake01` / `futex_wait01` | 均通过 | 均通过 | 双 libc，`setpgid03` 修复后同轮 24 分片回归；固定 Dev Container、竞赛 ELF 和快照。 |
| `munmap01` | 通过 | 通过 | 双 libc，`close_range01` 修复回归同轮；固定 Dev Container、竞赛 ELF 和快照。 |
| `setsid01` / `setpgid03` | 分别 2、3 TPASS | 分别 2、3 TPASS | 双 libc；LA `setsid01` 基线 2 TFAIL；`setpgid03` 基线 checkpoint 超时。 |
| `pidfd_open02` | 3 TPASS | 3 TPASS | 双 libc；LA 修复前 2 TPASS、1 TFAIL；非法 PID 错误为 `ESRCH`。 |
| `sched_yield01` | 1 TPASS | 1 TPASS | 双 libc；RV glibc 首轮未进入用例，单独重跑通过。 |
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
| `pwritev01` | 3 通过、0 失败 | 3 通过、0 失败 | LA：2026-12-10，固定 Dev Container `starryos-dev:20260510`、QEMU 10.0.2、1 GiB、单核、公开盘 `SNAPSHOT=y`；双 libc 返回长度、显式偏移内容及当前文件偏移断言通过。RV 双 libc 坏 iovec 探针：坏首段 `-1/EFAULT` 且文件长度 0；跨入 `PROT_NONE` 返回 4、文件长度 20、偏移 16 写入 `AAAA`；有效 7 字节后接坏段返回 7、文件长度 23、空隙为零且源数据不变。LA 坏 iovec 未测（公开盘无探针，现有探针为 RV ELF）。 |
| `pwritev201` | 3 通过、3 失败 | 3 通过、3 失败 | RV 与 LA glibc 的三个显式偏移项通过；三个 `offset=-1` 项返回 `EINVAL (22)`，LTP 预期 64。LA musl 的三个显式偏移和三个 `offset=-1` 项均通过（6/6）。仅测零 flags；独立 fsync 探针 8 次调用均返回 0、调用后读回前缀一致，不代表断电持久性。 |
| `preadv01` | 3 通过、0 失败 | 未运行 | RV 定向回归通过。 |
| `fcntl02` / `fcntl02_64` | 两用例各 6 通过、0 失败 | 修复前各 6 通过、2 失败；修复后各 6 通过、0 失败 | 2026-12-06 固定 Dev Container、QEMU 10.0.2、1 GiB、单核、`-snapshot` 定向复测。LA 原先在下限 10、100 时均返回 4；修复后分别返回 10、100。各用例退出 0。 |
| `fcntl29` / `dup01` | 分别 3、2 通过，0 失败 | 分别 3、2 通过，0 失败 | 同轮验证 `F_DUPFD_CLOEXEC` 设置 `FD_CLOEXEC`，普通 `dup` 通过。 |
| `bpf_map01` 官方版本复测 | 5 pass、4 fail；LTP 状态码 1 | 未运行 | `bpf` syscall 被分派到 `sys_dummy_fd` 并为各命令伪造 fd/成功返回；因此部分创建、更新断言假通过。空 HASH 查询未返回 `ENOENT`，HASH/ARRAY 查询值不符，ARRAY 预分配值非零。 |
| `bpf_prog03` 官方版本复测 | 0 pass、1 fail、1 broken；LTP 状态码 3 | 未运行 | map 命令与 `BPF_PROG_LOAD` 均返回伪造 fd，用例报告“Loaded bad eBPF”；随后 `SO_ATTACH_BPF` 返回 `ENOPROTOOPT (92)` 并中止。BPF verifier 未加载或执行该程序；该结果不证明漏洞可利用或安全通过。 |
| `adjtimex01` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | glibc 路径调用 `clock_adjtime`，musl 路径调用 `adjtimex`；两者在保存当前参数时均返回 `ENOSYS (38)`，未执行调整断言。 |
| `adjtimex02` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 记录状态码 6 | 未运行 | glibc `clock_adjtime`、musl `adjtimex` 均在保存当前参数时返回 `ENOSYS (38)`；权限、无效地址和 tick 范围断言未执行。musl 另有恢复参数警告。 |
| `adjtimex03` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | glibc `clock_adjtime`、musl `adjtimex` 对无效 mode 预期返回 `EINVAL`，实际均返回 `ENOSYS (38)`；泄漏检查未继续。 |


### ltp-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| `recv01` / `recvfrom01` / `sendto01` | 分别 3 通过 2 失败、3 通过 4 失败、4 通过 6 失败 | 分别 3 通过 2 失败、3 通过 4 失败、4 通过 6 失败 | 基线三个用例均在 TCP connect `0.0.0.0` 时 TBROK；按绑定源或默认 loopback 规范化后继续执行，后续 flags、地址参数与错误码断言仍失败。环境及覆盖同 glibc 表。 |
| TCP `0.0.0.0` 连接探针 | 六个场景的客户端结果符合本机 Linux 对照 | 六个场景的客户端结果符合本机 Linux 对照 | RV/LA musl：逐行核对未绑定、通配符、loopback 和 QEMU 网卡源地址的目标选择，以及端口 0、未监听的 `ECONNREFUSED`；未验证服务端 accept、数据往返、glibc 探针及其他地址。 |
| `connect01` / `connect02` / `bind01` | 7 通过 / 最终候选未复测 / 7 通过 | 7 通过 / 最终候选未复测 / 7 通过 | `connect02` 在上一版候选因 IPv6 socket 不支持而 TCONF，最终候选未复测。 |
| `clock_getres01` | 44 通过、0 失败 | 修复前 40 通过、4 失败；修复后 44 通过、0 失败 | 与 glibc 同轮同配置。合法时钟仍可读取分辨率，非法 ID 返回 `EINVAL`。 |
| `clock_gettime02` | 10 通过、0 失败 | 修复前 8 通过、2 失败；修复后 10 通过、0 失败 | 非法 ID 和有效 ID 配坏指针分别返回 `EINVAL` 和 `EFAULT`。 |
| `clock_nanosleep01` | 12 通过、0 失败、2 跳过 | 修复前 11 通过、1 失败、2 跳过；修复后 12 通过、0 失败、2 跳过 | 同轮确认 `EOPNOTSUPP`、`EINTR`、直调 syscall 的 `EFAULT`。另外两个 libc 包装层坏指针子项仍为 `TCONF`。 |
| 全量执行状态 | 部分运行；续跑 412/453 个分片进程结束、41 个超时 | 部分运行；续跑 313/379 个分片进程结束、66 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| `clock_gettime01` | 16 通过、0 失败 | 修复前准备阶段超时；修复后 16 通过、0 失败 | 与 glibc 同轮同配置；LA 的两个调用变体均完成，无失败或跳过。 |
| `getitimer01` / `setitimer01` / `getrusage01` / `times01` | 分别 30、18、2、1 通过，0 失败 | 分别 30、18、2、1 通过，0 失败 | 同轮定向回归，包含 `SIGALRM`、`SIGVTALRM` 和 `SIGPROF` 的交付。 |
| `close_range02` 定向回归 | 11 pass、0 fail、状态码 0 | 11 pass、0 fail、状态码 0 | LA 基线以 `UINT_MAX` 为上下界返回 `EINVAL`，`CLOSE_RANGE_UNSHARE` 后挂起。修复后两者均通过，子任务关闭 fd 不影响共享原表的父任务；单独探针同时验证同进程线程、`exec` 和自身 `pidfd_getfd`。固定 Dev Container，1 GiB、单核、`-snapshot` |
| `access01` 定向回归 | 修复前 150 pass、49 fail、状态码 1；修复后 199 pass、0 fail、状态码 0 | 未运行 | 基线中 root 访问权限允许的文件错误返回 `EACCES (13)`，nobody 对缺少目录搜索权限的路径访问却成功；修复后拒绝项为预期 `EACCES (13)`。另一次运行在 79 pass 后记录 `Test timeouted, sending SIGKILL!`、`TBROK: Test killed! (timeout?)`，1 `TBROK`、状态码 2；隔离复跑和本轮回归通过。超时原因未确认，日志未见 panic 或内核故障 |
| `clock_nanosleep02` | 准备阶段 `TBROK`，未验证计时断言 | 7 通过、0 失败 | LA 在固定 Dev Container 及 Debian 12 上均通过，不绑核，覆盖 1 ms 至 1 s 七档原 LTP 阈值；未复测线上平台。RV 首轮、重跑和未含 LA 改动的 `92857ec6` 基线均在准备阶段中断；此前 LA 基线自由调度存在失败。 |
| `nanosleep01` / `nanosleep02` | 分别 7、2 通过，0 失败 | 分别 7、2 通过，0 失败 | 定向检查短时延和信号中断；Debian 另独立复测 LA `nanosleep01`，未复测线上平台。此前基线短睡眠单路亦有失败。 |
| `accept03` 定向回归 | 修复前 20 pass、2 fail、1 skip、状态码 1；修复后 22 pass、1 skip、状态码 0 | 未运行 | 基线 O_PATH/open_tree fd 的 `accept()` 错误返回 `ENOTSOCK (88)`，预期 `EBADF (9)`；修复后两者均为 `EBADF (9)`，普通非 socket fd 为 `ENOTSOCK (88)`。`memfd_secret` 因 `ENOSYS (38)` 跳过；日志含 `Invalid syscall number: 18446744073709551615` 和 `TCONF: ENOSYS (38)`，无 panic |
| `fchownat01` / `fchownat02` / `fstatat01` / `statx03` | 分别 5、1、6、7 通过，0 失败 | 分别 5、1、6、7 通过，0 失败 | 与 glibc 同轮同配置。LA 的 `fchownat01`、`fstatat01` 分别从 1 项失败降至 0；其他文件权限和路径用例未纳入本轮。 |
| `bind01` 定向回归 | 修复前 6 pass、1 fail、状态码 1；修复后 7 pass、0 fail、状态码 0 | 未运行 | 基线绑定非本地地址成功，预期 `EADDRNOTAVAIL (99)`；修复后相关 errno 断言覆盖 `EINVAL (22)`、`ENOTSOCK (88)`、`EAFNOSUPPORT (97)`、`EADDRNOTAVAIL (99)`、`EBADF (9)`、`ENOTDIR (20)`。2026-12-06 特权端口修复回归仍为 7 pass、0 fail。只见启动期 `No vsock device found!` 警告，无 panic |
| `bind02` 定向回归 | 修复前 0 pass、1 fail、case status 1；修复后 1 pass、0 fail、case status 0 | 未运行 | LTP 降为 nobody 后绑定 TCP 463，预期 `EACCES (13)`；修复前 bind 成功，修复后返回 `EACCES`。无准备错误、`TBROK`、`TCONF`、超时或 panic；有启动期 `No vsock device found!`、`No display device found!` 警告；host status 0。当前仅对 effective UID 0 放行特权端口，capability 支持边界见 [`results.md`](results.md)。 |
| `bind04` UNIX pathname stream | pathname TPASS；seqpacket TCONF | pathname TPASS；seqpacket TCONF | seqpacket 为 `ESOCKTNOSUPPORT`；仅 pathname stream 通信通过。 |
| `bind05` UNIX pathname/abstract datagram | pathname/abstract 均 TPASS；后续 IPv4 UDP TBROK | pathname/abstract 均 TPASS；后续 IPv4 UDP TBROK | IPv4 loop UDP 服务端 `read()` 返回 `ENOTCONN`；由 T-20261208-005 跟踪。 |
| `flock01/02/03/04/06` | 分别 3、3、3、6、4 pass；0 fail、0 skip | 分别 3、3、3、6、4 pass；0 fail、0 skip | 双 libc，固定 Dev Container、QEMU 10.0.2、1 GiB、单核、快照；合并前含 `close_range` 修复的默认分支复测共 19 pass，状态码 0。LA 基线 `flock02`、`flock04` 有错误成功。 |
| `getrandom01/02/03/04/05` | 分别 4、4、9、1、2 pass；0 fail、0 skip | 分别 4、4、9、1、2 pass；0 fail、0 skip | 双 libc、公开盘，固定 Dev Container、QEMU 10.0.2、1 GiB、单核、快照，状态码 0；LA `getrandom05` 修复前 1 pass、1 fail，修复后无效标志 `EINVAL`、不可访问缓冲区 `EFAULT`。 |
| `close_range01` | 4 TPASS | 4 TPASS | 双 libc 原版 LTP，固定 Dev Container、快照直接加载竞赛 ELF；tmpfs 四种 fd 操作，0 失败或中断；LA 基线 taint 前置检查 `ENOENT` / `TBROK`，未覆盖断言；新节点不覆盖 Linux 全部 taint 类型。 |
| `getpgid01` / `gettid01` / `clone01` / `pidfd_open01` | 分别 8、2、2、1 TPASS | 分别 8、2、2、1 TPASS | 双 libc，固定 Dev Container、快照；LA `getpgid01` 基线 6 TPASS、1 TFAIL、1 TBROK（`/proc/1/stat` 不存在）；RV glibc `clone01` 首轮用例开始前超时，单路重测通过。 |
| `tgkill01` / `set_tid_address01` | 未在该 PID/TID 回归中复测 | 各 1 TPASS，无失败或中断 | 双 libc，固定 Dev Container、快照；另在进程组回归中两架构 `tgkill01` 分片结束且无 TFAIL、TBROK、TCONF。 |
| `waitpid01` / `waitpid03` / `waitid01` / `waitid02` | 未在该轮复测 | 分别 126、2、5、1 通过；`waitpid01` 另 2 跳过（core dump 限制） | 双 libc，固定 Dev Container、单路绑定容器 CPU 0、竞赛 ELF 和原盘快照；该轮未复现间歇 `waitpid EINTR`。 |
| `waitid03–11` / `waitpid04/06–13` / `wait401–403` | 未在该轮复测 | 分片均报告通过 | 仅 musl；同轮单路绑容器 CPU 0、竞赛 ELF 和原盘快照。 |
| `close_range02` / `futex_wait01` 等待回归 | 未在该轮复测 | 分别 11、4 通过 | 双 libc，同轮单路绑 CPU 0；未复现间歇 `waitpid EINTR`，未修改等待实现。 |
| `pidfd_open03` | 通过 | 通过 | 双 libc；RV musl 首轮超时，单路重测通过。 |
| `setpgid01` / `getsid01` / `getpgid01` / `tgkill01` | 分片结束，无 TFAIL、TBROK、TCONF | 分片结束，无 TFAIL、TBROK、TCONF | 双 libc 进程组回归；固定 Dev Container，双架构竞赛 ELF 和快照。 |
| `setpgid02` / `execve01` / `futex_wake01` / `futex_wait01` | 均通过 | 均通过 | 双 libc，`setpgid03` 修复后同轮 24 分片回归；固定 Dev Container、竞赛 ELF 和快照。 |
| `munmap01` | 通过 | 通过 | 双 libc，`close_range01` 修复回归同轮；固定 Dev Container、竞赛 ELF 和快照。 |
| `setsid01` / `setpgid03` | 分别 2、3 TPASS | 分别 2、3 TPASS | 双 libc；LA `setsid01` 基线 2 TFAIL；`setpgid03` 基线 checkpoint 超时。 |
| `pidfd_open02` | 3 TPASS | 3 TPASS | 双 libc；LA 修复前 2 TPASS、1 TFAIL；非法 PID 错误为 `ESRCH`。 |
| `sched_yield01` | 1 TPASS | 1 TPASS | 双 libc；RV glibc 首轮未进入用例，单独重跑通过。 |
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
| `pwritev01` | 3 通过、0 失败 | 3 通过、0 失败 | LA：2026-12-10，固定 Dev Container `starryos-dev:20260510`、QEMU 10.0.2、1 GiB、单核、公开盘 `SNAPSHOT=y`；双 libc 返回长度、显式偏移内容及当前文件偏移断言通过。坏 iovec 探针仅覆盖 RV，LA 未测。 |
| `pwritev201` | 3 通过、3 失败 | 6 通过、0 失败 | RV 三个 `offset=-1` 项返回 `EINVAL`，LTP 预期 64；LA musl 的三个显式偏移及三个 `offset=-1` 项均通过。仅测零 flags。 |
| `preadv01` | 3 通过、0 失败 | 未运行 | RV 定向回归通过。 |
| `bpf_map01` 官方版本复测 | 5 pass、4 fail；LTP 状态码 1 | 未运行 | 与 glibc 结果相同：`sys_dummy_fd` 伪造 BPF 命令成功，造成部分假通过；空 HASH 查询 errno、HASH/ARRAY 数据和 ARRAY 初值断言失败。 |
| `bpf_prog03` 官方版本复测 | 0 pass、1 fail、1 broken；LTP 状态码 3 | 未运行 | 与 glibc 结果相同：伪造 `BPF_PROG_LOAD` 成功后报告加载恶意程序；`SO_ATTACH_BPF` 返回 `ENOPROTOOPT (92)`，程序未由 verifier 加载或执行。 |
| `adjtimex01` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | musl `adjtimex` 返回 `ENOSYS (38)`，保存当前参数时中止，未执行调整断言。 |
| `adjtimex02` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 记录状态码 6 | 未运行 | musl `adjtimex` 在保存当前参数时返回 `ENOSYS (38)`；权限、无效地址和 tick 范围断言未执行，并出现恢复参数警告。 |
| `adjtimex03` 官方版本复测 | 0 pass、0 fail、1 broken；LTP 状态码 2 | 未运行 | musl `adjtimex` 对无效 mode 返回 `ENOSYS (38)`，预期 `EINVAL`；泄漏检查未继续。 |

### lua-glibc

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


### lua-musl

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


### netperf-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 通过 | LA glibc 复测报告 success |


### netperf-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 通过 | 通过 | LA musl 原脚本三轮均报告 success |
| netperf TCP_RR (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf UDP_RR (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |
| netperf UDP_STREAM (Trans. Rate/sec) | 通过 | 通过 | LA musl 复测报告 success |

## 管道原子性定向回归

T-20261209-001：固定 Dev Container、QEMU 10.0.2、1 GiB、双核、`SNAPSHOT=y`，LA/RV musl 管道探针均通过非阻塞短写、并发写、扩容、读端关闭及 guest 状态检查；Linux 对照通过。两架构直接启动 ELF，构建目录无裸 `.bin`。阻塞写和扩容唤醒用例不能证明写者已注册内核等待队列；平台 `test_pipe` 评分差异的根因仍未确认。

## UNIX 抽象地址定向回归

T-20261209-009：以默认分支 `2bd20aa9` 为基线，固定 Dev Container、QEMU 10.0.2、1 GiB、单核和 `SNAPSHOT=y`，LA/RV × musl/glibc 的 `unix_abstract_bind` 均通过，guest 状态均为 0。覆盖最后引用关闭和退出、并发绑定与重用、`CLONE_FILES`、`pidfd_getfd` 和 procfs。SCM_RIGHTS 并发压力通过，但不保证特定调度交错；QEMU 直接启动 ELF。

## UDP 接收定向回归

T-20261209-010：以默认分支 `29a4b31b` 为基线，固定 Dev Container、QEMU 10.0.2、1 GiB、单核和 `SNAPSHOT=y`，LA/RV × musl/glibc 的 UDP 合同各有 38 个预期 PASS 和唯一 guest END 0；LA/RV 双 libc 的 `unix_abstract_bind` 同样通过，guest 状态 0。QEMU 直接加载 ELF。Linux 对照确认重连前已入队报文保留；压力测试不能保证特定调度交错。

历史 RV glibc epoll 间歇失败及 RV musl 一次启动超时未定位，后续通过不能推翻这些结果；精确来源 `0.0.0.0:0` 因 raw socket 注入返回 `EPERM` 未实测。
