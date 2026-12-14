# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）本地测试状态

| 范围 | 环境与边界 |
| --- | --- |
| 本地测试 | RV64 / LA64 公开测试盘、QEMU 10.0.2、1 GiB、单核；具体用例的版本、快照和并发条件见对应结果。与线上平台分数分开记录。 |

## 测试点状态一览

| 测试点 | glibc-LA | glibc-RV | musl-LA | musl-RV |
| --- | --- | --- | --- | --- |
| basic | 本地集成（含 VFAT）60/102；实际挂载、卸载成功 | mount、umount 均通过；VFAT 标记可见性检查通过 | 本地集成（含 VFAT）60/102；实际挂载、卸载成功 | mount、umount 均通过；VFAT 标记可见性检查通过 |
| busybox | 54/55；未见 `busybox kill 10` 同名结果行 | 部分完成 | 54/55；未见 `busybox kill 10` 同名结果行 | 逐项见下表 |
| cyclictest | 四项均报告 success | 已运行；逐项状态见下表 | 四项失败；公开盘 musl 包装函数返回 `ENOSYS` | 已运行；逐项状态见下表 |
| iozone | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 | 测试组结束，但测量子进程报告 Segmentation fault | 已运行；逐项状态见下表 |
| iperf | 六项报告 success | 已运行；逐项状态见下表 | 六项报告 success | 已运行；逐项状态见下表 |
| libcbench | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 | 测试组已结束；单项不作通过判定 | 已运行；逐项状态见下表 |
| libctest | 177/220 | 有明确 FAIL 记录 | 215/220 | 部分完成 |
| lmbench | 已启动但测试组超时 | 已运行；逐项状态见下表 | 已启动但测试组超时 | 已运行；逐项状态见下表 |
| ltp | 本地最多 5 路并行：454 TFAIL、992 TCONF、147 未完成 | 部分运行，见下表 | 本地最多 5 路并行：465 TFAIL、1005 TCONF、105 未完成 | 部分运行，见下表 |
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
| test_mount | 通过 | 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_munmap | 通过| 部分通过（2/4） |  |
| test_open | 通过| 部分通过（1/3） |  |
| test_openat | 通过| 部分通过（3/4） |  |
| test_pipe | 通过| 部分通过（1/4） |  |
| test_read | 通过| 部分通过（1/3） |  |
| test_sleep | 通过| 部分通过（1/2） |  |
| test_times | 通过| 部分通过（1/6） |  |
| test_umount | 通过 | 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_uname | 通过| 通过（2/2） |  |
| test_unlink | 通过| 部分通过（1/2） |  |
| test_wait | 通过| 部分通过（1/4） |  |
| test_waitpid | 通过| 部分通过（1/4） |  |
| test_write | 通过| 部分通过（1/2） |  |
| test_yield | 通过 | 通过（4/4） | |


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
| test_mount | 通过 | 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_munmap | 通过| 部分通过（2/4） |  |
| test_open | 通过| 部分通过（1/3） |  |
| test_openat | 通过| 部分通过（3/4） |  |
| test_pipe | 通过| 部分通过（1/4） |  |
| test_read | 通过| 部分通过（1/3） |  |
| test_sleep | 通过| 部分通过（1/2） |  |
| test_times | 通过| 部分通过（1/6） |  |
| test_umount | 通过 | 部分通过（2/5） | VFAT 功能检查：RV、LA 均成功。 |
| test_uname | 通过| 通过（2/2） |  |
| test_unlink | 通过| 部分通过（1/2） |  |
| test_wait | 通过| 部分通过（1/4） |  |
| test_waitpid | 通过| 部分通过（1/4） |  |
| test_write | 通过| 部分通过（1/2） |  |
| test_yield | 通过 | 通过（4/4） | |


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
| iozone fwrite/fread 4 freaders (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone fwrite/fread 4 fwriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwrite/pread 4 pread readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 random readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 random writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 reverse readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 stride readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 re-readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |


### iozone-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone fwrite/fread 4 fwriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwrite/pread 4 pread readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 random readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 random writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone random-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 reverse readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone read-backwards 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone stride-read 4 stride readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 initial writers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 re-readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 readers (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| iozone write/read 4 rewriters (kb/sec) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |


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
| iperf BASIC_TCP (Mbits/sec) | 通过 | 通过 | |
| iperf BASIC_UDP (Mbits/sec) | 通过 | 通过 | |
| iperf PARALLEL_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf PARALLEL_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_TCP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |
| iperf REVERSE_UDP (Mbits/sec) | 通过 | 通过 | LA musl 复测报告 success |


### libcbench-glibc

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_big2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_bubble (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_sparse (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_thread_local (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_thread_stress (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_tiny1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_tiny2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_uselesslock (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_regex_compile ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("a{25}b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_stdio_putcgetc (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_memset (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strchr (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strlen (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_utf8_bigbuf (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_utf8_onebyone (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |


### libcbench-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_big2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_bubble (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_sparse (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_thread_local (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_thread_stress (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_tiny1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_malloc_tiny2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_pthread_uselesslock (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_regex_compile ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("(a\\|b\\|c)*d*b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） |  |
| libc-bench b_regex_search ("a{25}b") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_stdio_putcgetc (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_memset (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strchr (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strlen (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_utf8_bigbuf (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |
| libc-bench b_utf8_onebyone (0) (seconds) | 测试组已结束（单项不作通过判定；未计算分值） | 测试组已结束（单项不作通过判定；未计算分值） | |



### libctest-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| libctest dynamic argv | 通过 | 通过 |  |
| libctest dynamic basename | 通过 | 通过 |  |
| libctest dynamic clocale_mbfuncs | 通过 | 通过 |  |
| libctest dynamic clock_gettime | 通过 | 通过 |  |
| libctest dynamic crypt | 未见该变体的单项输出 | 未见该变体的单项输出 | |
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
| libctest static crypt | 未见该变体的单项输出 | 未见该变体的单项输出 | |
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
| libctest static pleval | 未见该变体的单项输出 | 未见该变体的单项输出 | |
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
| lmbench Signal handler installation:(microseconds) | 测试组已结束（单项不作通过判定；未计算分值） | 未运行 | |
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


### clone3 定向回归（musl、glibc）

2026-12-14，`9cf9ac43` 加 `fix/clone3-argument-size` 工作区修复，固定 Dev Container、公开盘快照、`MEM=1G SMP=1`。RV、LA 各按 libc 使用 `ltp-batch` 顺序执行下表，四个组合结果一致。修复前 RV musl 定向运行在 `clone302` 期间 panic；修复后不可读扩展返回 `EFAULT`，无效标志、信号和栈参数返回 `EINVAL`，无效 pidfd 写回后测试能继续。未单独验证全零扩展、非零扩展和超过一页的参数。

| 用例 | 每个组合的结果 | 状态 |
| --- | --- | --- |
| `clone302` | 12 TPASS | 0 |
| `clone301` | 7 TPASS；中间版本 RV musl 曾有一次父进程未收到信号，见 `T-20261214-008` | 0 |
| `clone303` | 1 TCONF，所需 cgroup v2 控制器挂载在 v1 | 32 |
| `getpid01` | 100 TPASS | 0 |
| `waitid01` | 5 TPASS | 0 |

### ltp-glibc

2026-12-14 在固定 Dev Container 禁网、公开盘快照下，从启动脚本提取有界单项函数，在 Ash 中定向执行原始文件。孤儿回收修复后，RV、LA（`MEM=1G SMP=1`）在父先退出、子先退出两种顺序下均确认原组消失，直接子进程状态分别为 17、0。下表的 cgroup 序列为 `cgroup_fj_proc`、`cgroup_regression_3_1.sh`、`cgroup_regression_3_2.sh`、`cgroup_regression_5_1.sh`；清组成功只表示可以继续执行。修复后未验证完整默认流程或平台评分。

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| 全量执行状态 | 部分运行；续跑 692/731 个分片进程结束、39 个超时 | 部分运行；续跑 451/571 个分片进程结束、120 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| 修复前有界默认流程 | 结果未核实 | 未启动 | LA musl 停组后未运行 glibc LTP；不以组结束标记判断通过 |
| 孤儿回收修复后默认流程 | 未启动 | 未启动 | 两架构均在 musl `clone302` 期间内核 panic，UnixBench 也未运行 |
| `clone3` 修复后默认流程 | 未启动 | 未启动 | 两架构均在 musl 组内存不足后停组，UnixBench 未运行 |
| 修复后 cgroup 序列 | 4 项限时，均为 143 | 4 项限时，均为 143 | 逐项确认清组，见 `T-20261214-005` |
| `waitid01` | 5 TPASS | 5 TPASS | 均为状态 0 |
| `waitpid01` | 126 TPASS、2 TCONF | 124 TPASS、1 TFAIL、2 TCONF | LA 基线也有间歇失败，见 `T-20261214-006` |
| `getpid01` 有界定向 | 100 TPASS，状态 0 | 100 TPASS，状态 0 | 原始程序，执行器确认清理 |
| `add_key04` 有界定向 | 1 TCONF，状态 32 | 1 TCONF，状态 32 | 原始程序，缺少 `keyctl`；非通过 |
| `cgroup_fj_proc` 有界定向 | 限时事件，状态 143 | 限时事件，状态 143 | 原始辅助程序无参数调用；退出与限时判定可能竞争 |



### ltp-musl

| 测试点 | RV 状态 | LA 状态 | 日志/说明 |
| --- | --- | --- | --- |
| 全量执行状态 | 部分运行；续跑 412/453 个分片进程结束、41 个超时 | 部分运行；续跑 313/379 个分片进程结束、66 个超时 | LA：首轮触发内存保护；RV/LA 的 `finished` 均仅表示进程结束，不代表测试通过 |
| 修复前有界默认流程 | 结果未核实 | 启动 112 项、111 项有状态；清理未确认后停组 | LA 在 `cgroup_regression_5_1.sh` 未确认进程组清理；3 项报告限时事件，剩余文件未运行，见 `T-20261214-005` |
| 孤儿回收修复后默认流程 | 启动 175 项、174 项有状态 | 启动 175 项、174 项有状态 | 两架构各 8 次限时后均继续，越过 `cgroup_regression_5_1.sh`；`clone302` 期间内核 panic，无该项状态，见 `T-20261214-007` |
| `clone3` 修复后默认流程 | 启动 241 项、240 项有状态 | 启动 241 项、240 项有状态 | 两架构 `clone302` 均为 12 TPASS、状态 0；各 11 次限时。`cve-2017-17052` 期间内存不足，该项无退出状态，见 `T-20261214-009` |
| 修复后 cgroup 序列 | 4 项限时，均为 143 | 4 项限时，均为 143 | 逐项确认清组，见 `T-20261214-005` |
| `waitid01` | 5 TPASS | 5 TPASS | 均为状态 0 |
| `waitpid01` | 124 TPASS、1 TFAIL、2 TCONF | 124 TPASS、1 TFAIL、2 TCONF | 两架构基线也有同一失败，见 `T-20261214-006` |
| `getpid01` 有界定向 | 100 TPASS，状态 0 | 100 TPASS，状态 0 | 原始程序，执行器确认清理 |
| `add_key04` 有界定向 | 1 TCONF，状态 32 | 1 TCONF，状态 32 | 原始程序，缺少 `keyctl`；非通过 |
| `cgroup_fj_proc` 有界定向 | 限时事件，状态 143 | 限时事件，状态 143 | 原始辅助程序无参数调用；退出与限时判定可能竞争 |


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
