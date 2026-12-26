# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-25 22:19:10 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-25 23:26:20.335259+08:00 |
| 评测结束 | 2026-12-26 01:04:13.795482+08:00 |
| 源码版本 | 本次提测基线为 `d969bac76cb653a78839d30b832265eb46360c91`，平台未显示提交哈希。 |
| 内核版本 | 实际加载的 ELF 哈希未核实 |
| LTP 覆盖 | RV、LA 串口均显示竞赛清单请求 792 项。两份日志均在 `ltp-musl` 达到 1 MB 上限被截断，均截至第 520 项 `pipe11`。后续结果以平台评分为准。 |
| LTP 明细 | 两架构的 musl、glibc 各有 788 项评分。平台均未列出清单中的 `data_space`、`ftest02`、`set_robust_list01` 和 `stack_space`。`-` 表示平台未列出该项结果，不计作零分。 |
| 总分口径 | 总分按平台公布值记录，与分项之和不同。 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 102 | 102 | 102 | 102 | 408 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 7.32032864336656 | 7.671498001918581 | 0.0 | 7.032202180521009 | 22.02402882580615 |
| iozone | 39.755658233854966 | 39.72019774552262 | 39.70449110914696 | 39.67370610079709 | 158.85405318932163 |
| iperf | 7.193488087913591 | 7.167090186489398 | 7.193488087913591 | 7.196384864202404 | 28.750451226518983 |
| libcbench | 38.394749043385694 | 37.12619317224485 | 35.256805096392895 | 32.371593111369336 | 143.14934042339277 |
| libctest | - | - | 215 | 215 | 430 |
| lmbench | 60.12479324811081 | 60.40643074363216 | 60.59957726795463 | 60.410301762257916 | 241.5411030219555 |
| ltp | 5208 | 5213 | 5214 | 5211 | 20846 |
| lua | 9 | 9 | 9 | 9 | 36 |
| netperf | 9.529023368894364 | 9.484098439775325 | 9.520750182949042 | 9.479370187453128 | 38.01324217907186 |
| 总分 | 5535.318040625526 | 5539.575508289583 | 5746.275111744357 | 5747.163558206601 | 2722.332218866067 |

## 测试样例明细

### basic-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| test_brk | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_chdir | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_clone | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_close | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_dup | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_dup2 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_execve | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_exit | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_fork | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_fstat | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_getcwd | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_getdents | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_getpid | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_getppid | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_gettimeofday | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mkdir | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mmap | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mount | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_munmap | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_open | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_openat | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_pipe | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_read | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_sleep | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_times | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| test_umount | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_uname | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_unlink | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_wait | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_waitpid | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_write | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_yield | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| 总分 |  |  | 102 |  |  | 102 | 204 |

### basic-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| test_brk | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_chdir | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_clone | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_close | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_dup | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_dup2 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_execve | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_exit | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_fork | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_fstat | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_getcwd | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_getdents | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_getpid | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_getppid | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_gettimeofday | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mkdir | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mmap | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_mount | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_munmap | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_open | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_openat | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_pipe | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_read | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_sleep | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_times | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| test_umount | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| test_uname | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_unlink | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_wait | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_waitpid | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_write | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_yield | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| 总分 |  |  | 102 |  |  | 102 | 204 |

### busybox-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| busybox [ -f test.txt ] | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox ash -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox basename /aaa/bbb | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cal | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cat test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox clear | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cp busybox_cmd.txt busybox_cmd.bak | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cut -c 3 test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox date | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox df | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox dirname /aaa/bbb | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox dmesg | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox du | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "#### file opration test" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "#### independent command test" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "1111111" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "2222222" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "aaaaaaa" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "bbbbbbb" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "ccccccc" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "hello world" > test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox expr 1 + 1 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox false | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox find -name "busybox_cmd.txt" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox free | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox grep hello busybox_cmd.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox head test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hexdump -C test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hwclock | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox kill 10 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| busybox ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox md5sum test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox mkdir test_dir | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox more test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox mv test_dir test | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox od test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox printf "abcn" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox ps | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox pwd | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rm busybox_cmd.bak | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rm test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rmdir test | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sh -c 'sleep 5' & ./busybox kill $! | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sh -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sleep 1 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sort test.txt \| ./busybox uniq | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox stat test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox strings test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox tail test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox touch test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox true | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uname | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uptime | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox wc test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox which ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| 总分 |  |  | 54 |  |  | 54 | 108 |

### busybox-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| busybox [ -f test.txt ] | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox ash -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox basename /aaa/bbb | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cal | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cat test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox clear | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cp busybox_cmd.txt busybox_cmd.bak | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cut -c 3 test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox date | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox df | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox dirname /aaa/bbb | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox dmesg | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox du | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "#### file opration test" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "#### independent command test" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "1111111" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "2222222" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "aaaaaaa" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "bbbbbbb" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "ccccccc" >> test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox echo "hello world" > test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox expr 1 + 1 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox false | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox find -name "busybox_cmd.txt" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox free | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox grep hello busybox_cmd.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox head test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hexdump -C test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hwclock | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox kill 10 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| busybox ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox md5sum test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox mkdir test_dir | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox more test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox mv test_dir test | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox od test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox printf "abcn" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox ps | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox pwd | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rm busybox_cmd.bak | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rm test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rmdir test | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sh -c 'sleep 5' & ./busybox kill $! | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sh -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sleep 1 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sort test.txt \| ./busybox uniq | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox stat test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox strings test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox tail test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox touch test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox true | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uname | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uptime | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox wc test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox which ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| 总分 |  |  | 54 |  |  | 54 | 108 |

### cyclictest-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.9054779806659505 | 1862.0 | 1.4720730397422126 | 3.377551020408163 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.976975531488167 | 1558.125 | 1.9926193341355796 | 3.9695948656237467 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.869465648854962 | 1310.0 | 1.9015267175572519 | 3.770992366412214 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.9195788409095014 | 13842.75 | 1.9541095519315166 | 3.873688392841018 |
| 总分 |  | 7.671498001918581 |  | 7.32032864336656 | 14.991826645285142 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.6041890440386681 | 1862.0 | 0.0 | 1.6041890440386681 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.9297232250300842 | 1558.125 | 0.0 | 1.9297232250300842 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.566412213740458 | 1310.0 | 0.0 | 1.566412213740458 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.9318776977117986 | 13842.75 | 0.0 | 1.9318776977117986 |
| 总分 |  | 7.032202180521009 |  | 0.0 | 7.032202180521009 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 534744.94 | 7123.18 | 1.9866792942444673 | 628212.56 | 7123.18 | 1.9886611945485457 | 3.9753404887930133 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 354697.84 | 3204.25 | 1.9909662545449953 | 400470.41 | 3204.25 | 1.9919987846293064 | 3.9829650391743017 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 615783.06 | 14183.61 | 1.976966547277218 | 725647.62 | 14183.61 | 1.9804538599602932 | 3.957420407237511 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 520362.06 | 3724.0 | 1.9928434444279046 | 600291.25 | 3724.0 | 1.9937963446910145 | 3.986639789118919 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 500007.5 | 3609.25 | 1.9927816082758758 | 584126.31 | 3609.25 | 1.9938211137930082 | 3.986602722068884 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 614285.88 | 8305.9 | 1.9864787710894478 | 705735.19 | 8305.9 | 1.988230854692112 | 3.9747096257815597 |
| iozone random-read 4 initial writers (kb/sec) | 500007.5 | 3401.72 | 1.9931966620500692 | 584126.31 | 3401.72 | 1.9941763965399881 | 3.987373058590057 |
| iozone random-read 4 random readers (kb/sec) | 435736.22 | 11082.03 | 1.9745671131034275 | 485317.69 | 11082.03 | 1.9771654109702863 | 3.951732524073714 |
| iozone random-read 4 random writers (kb/sec) | 426477.03 | 7140.81 | 1.9832562846350716 | 469970.31 | 7140.81 | 1.9848058274149276 | 3.9680621120499993 |
| iozone random-read 4 rewriters (kb/sec) | 613934.62 | 7196.32 | 1.988278360975962 | 705735.19 | 7196.32 | 1.989803087472512 | 3.9780814484484743 |
| iozone read-backwards 4 initial writers (kb/sec) | 499949.31 | 3331.39 | 1.9933365444588773 | 584126.31 | 3331.39 | 1.994296798581115 | 3.9876333430399926 |
| iozone read-backwards 4 reverse readers (kb/sec) | 442150.84 | 10743.42 | 1.9757019120443151 | 486913.28 | 10743.42 | 1.9779356603294944 | 3.9536375723738093 |
| iozone read-backwards 4 rewriters (kb/sec) | 613934.62 | 4906.05 | 1.9920088396383315 | 705619.25 | 4906.05 | 1.9930471709778326 | 3.985056010616164 |
| iozone stride-read 4 initial writers (kb/sec) | 499716.62 | 3468.09 | 1.9930598866213416 | 584126.31 | 3468.09 | 1.994062773854511 | 3.9871226604758525 |
| iozone stride-read 4 rewriters (kb/sec) | 613846.88 | 7004.64 | 1.988588945829618 | 705619.25 | 7004.64 | 1.990073059939904 | 3.9786620057695217 |
| iozone stride-read 4 stride readers (kb/sec) | 435559.47 | 11848.11 | 1.9727979511041283 | 482103.59 | 11848.11 | 1.9754241406914228 | 3.948222091795551 |
| iozone write/read 4 initial writers (kb/sec) | 485262.88 | 3524.04 | 1.992737874366158 | 584126.31 | 3524.04 | 1.9939669897765777 | 3.9867048641427356 |
| iozone write/read 4 re-readers (kb/sec) | 626288.88 | 13064.75 | 1.979139418857317 | 739898.56 | 13064.75 | 1.9823425119248779 | 3.961481930782195 |
| iozone write/read 4 readers (kb/sec) | 624740.19 | 13135.64 | 1.9789742356738727 | 737231.5 | 13135.64 | 1.9821824759251334 | 3.9611567115990063 |
| iozone write/read 4 rewriters (kb/sec) | 614285.88 | 7471.07 | 1.9878377963042224 | 705735.19 | 7471.07 | 1.9894137771421034 | 3.977251573446326 |
| 总分 |  |  | 39.72019774552262 |  |  | 39.755658233854966 | 79.47585597937758 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 131740.16 | 7123.18 | 1.9459300793319212 | 141590.12 | 7123.18 | 1.9496915462745565 | 3.895621625606478 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 362879.16 | 3204.25 | 1.9911699255476671 | 393247.0 | 3204.25 | 1.9918518132369731 | 3.9830217387846405 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 597784.75 | 14183.61 | 1.9762730481163997 | 684042.06 | 14183.61 | 1.9792650030905994 | 3.9555380512069993 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 504886.03 | 3724.0 | 1.9926240779528006 | 573365.19 | 3724.0 | 1.993505012049999 | 3.9861290900028 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 495851.25 | 3609.25 | 1.992721103355089 | 557078.56 | 3609.25 | 1.9935211112773754 | 3.9862422146324645 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 605197.25 | 8305.9 | 1.9862757142402745 | 670585.12 | 8305.9 | 1.9876139512311277 | 3.973889665471402 |
| iozone random-read 4 initial writers (kb/sec) | 495908.53 | 3401.72 | 1.9931404285383032 | 557078.56 | 3401.72 | 1.9938936440131532 | 3.9870340725514564 |
| iozone random-read 4 random readers (kb/sec) | 422949.25 | 11082.03 | 1.9737982039216289 | 461685.16 | 11082.03 | 1.9759965644119901 | 3.9497947683336188 |
| iozone random-read 4 random writers (kb/sec) | 420712.03 | 7140.81 | 1.983026846177895 | 449508.59 | 7140.81 | 1.984114185671068 | 3.9671410318489633 |
| iozone random-read 4 rewriters (kb/sec) | 605538.56 | 7196.32 | 1.9881158352657178 | 670585.12 | 7196.32 | 1.9892685957600729 | 3.977384431025791 |
| iozone read-backwards 4 initial writers (kb/sec) | 495908.53 | 3331.39 | 1.9932822490470168 | 557150.81 | 3331.39 | 1.994020667402422 | 3.9873029164494387 |
| iozone read-backwards 4 reverse readers (kb/sec) | 427921.75 | 10743.42 | 1.9748939613375576 | 465437.56 | 10743.42 | 1.9769175912661625 | 3.9518115526037203 |
| iozone read-backwards 4 rewriters (kb/sec) | 605197.25 | 4906.05 | 1.9918934694432269 | 670689.81 | 4906.05 | 1.992685068526686 | 3.984578537969913 |
| iozone stride-read 4 initial writers (kb/sec) | 495851.25 | 3468.09 | 1.9930057855052297 | 557078.56 | 3468.09 | 1.993774504622831 | 3.9867802901280607 |
| iozone stride-read 4 rewriters (kb/sec) | 605538.56 | 7004.64 | 1.9884323799296943 | 670585.12 | 7004.64 | 1.989554435684466 | 3.9779868156141607 |
| iozone stride-read 4 stride readers (kb/sec) | 422283.88 | 11848.11 | 1.9719427840816466 | 458775.53 | 11848.11 | 1.974174494441759 | 3.9461172785234053 |
| iozone write/read 4 initial writers (kb/sec) | 495908.53 | 3524.04 | 1.9928937701474907 | 557367.69 | 3524.04 | 1.9936773514804922 | 3.986571121627983 |
| iozone write/read 4 re-readers (kb/sec) | 604856.31 | 13064.75 | 1.9784002418690152 | 692758.38 | 13064.75 | 1.981140971546241 | 3.959541213415256 |
| iozone write/read 4 readers (kb/sec) | 603411.69 | 13135.64 | 1.9782310481919898 | 690419.81 | 13135.64 | 1.9809744161309624 | 3.9592054643229524 |
| iozone write/read 4 rewriters (kb/sec) | 605197.25 | 7471.07 | 1.9876551487965288 | 670062.0 | 7471.07 | 1.9888501810280244 | 3.976505329824553 |
| 总分 |  |  | 39.67370610079709 |  |  | 39.70449110914696 | 79.37819720994403 |

### iperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.4486923758865249 | 796.0 | 1.436707427536232 | 2.885399803422757 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 1.0 | 393.0 | 1.0 | 2.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0229007633587788 | 1310.72 | 1.0 | 2.0229007633587788 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 1.0 | 2.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.6954970472440944 | 792.0 | 1.7567806603773586 | 3.452277707621453 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 7.167090186489398 |  | 7.193488087913591 | 14.36057827440299 |

### iperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.456402972027972 | 796.0 | 1.436707427536232 | 2.893110399564204 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 1.0 | 393.0 | 1.0 | 2.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0518518518518518 | 1310.72 | 1.0 | 2.051851851851852 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 1.0 | 2.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.6881300403225805 | 792.0 | 1.7567806603773586 | 3.444910700699939 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 7.196384864202404 |  | 7.193488087913591 | 14.389872952115995 |

### libcbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.859742194659247 | 0.118578071 | 1.8506028150854301 | 3.7103450097446773 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.8955360639960366 | 0.107088632 | 1.8923916592752814 | 3.787927723271318 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.834715748554873 | 0.36015349 | 1.8336944062377405 | 3.6684101547926136 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.8447412877242357 | 0.384919462 | 1.8437730592068633 | 3.688514346931099 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0931900715111391 | 0.096989785 | 1.1191174410789755 | 2.2123075125901144 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.0869114706813328 | 0.09632549 | 1.1004412227749893 | 2.1873526934563223 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.4319458656097237 | 0.014186324 | 1.483682312627288 | 2.9156281782370117 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.4386793836065221 | 0.010810043 | 1.5004321444419786 | 2.9391115280485005 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9977530104808705 | 2.9977530104808707 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.8860708577959624 | 1.284791557 | 1.9994162632872905 | 3.885487121083253 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.358195293062726 | 1.006433722 | 1.328258378846332 | 2.686453671909058 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.3745764111247614 | 0.088259223 | 1.41985417206766 | 2.7944305831924217 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.7932643678831925 | 0.083251251 | 1.7947449462351022 | 3.5880093141182945 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.2677529532663745 | 0.767822967 | 1.2697760107506655 | 2.53752896401704 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.619086352212364 | 0.765147171 | 1.6213721608336182 | 3.240458513045982 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.3608830750080045 | 0.025313365 | 1.360780362468601 | 2.7216634374766056 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.9843744092739748 | 0.036977802 | 1.9837318616179511 | 3.968106270891926 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.9965273662743817 | 0.109599811 | 1.9949268160690532 | 3.9914541823434346 |
| 总分 |  | 37.12619317224485 |  | 38.394749043385694 | 75.52094221563053 |

### libcbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.7393143627711738 | 0.118578071 | 1.7518159997728415 | 3.4911303625440153 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.786577720032879 | 0.107088632 | 1.7898901164411176 | 3.576467836473997 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.597671259551032 | 0.36015349 | 1.7722689012398576 | 3.3699401607908896 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.3907969766413109 | 0.384919462 | 1.7928571873562476 | 3.1836541639975584 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0 | 0.096989785 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.0 | 0.09632549 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.0 | 0.014186324 | 1.5382982934832166 | 2.5382982934832166 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.2036941943709196 | 0.010810043 | 1.570681633736332 | 2.7743758281072517 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9996335024575258 | 2.9996335024575256 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.8575523017699904 | 1.284791557 | 1.9993638812494159 | 3.8569161830194063 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.801892270060482 | 1.006433722 | 1.7946315534924018 | 3.596523823552884 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.0 | 2.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.0 | 0.083251251 | 1.0 | 2.0 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.4652096672695647 | 0.767822967 | 1.4670600807907326 | 2.932269748060297 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.5288843589019818 | 0.765147171 | 1.5437717824353037 | 3.0726561413372853 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.236532163937904 | 2.236532163937904 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.0 | 0.036977802 | 1.0 | 2.0 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.0 | 0.109599811 | 1.0 | 2.0 |
| 总分 |  | 32.371593111369336 |  | 35.256805096392895 | 67.62839820776223 |

### libctest-musl

| 测试点 | rv / pass | rv / score | la / pass | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libctest dynamic argv | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic basename | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic clocale_mbfuncs | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic clock_gettime | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic crypt | 0 | 0 | 0 | 0 | 0 |
| libctest dynamic daemon_failure | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic dirname | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic dlopen | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic dn_expand_empty | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic dn_expand_ptr_0 | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic env | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fdopen | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fflush_exit | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fgets_eof | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fgetwc_buffering | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fnmatch | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fpclassify_invalid_ld80 | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fscanf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic ftello_unflushed_append | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fwscanf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic getpwnam_r_crash | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic getpwnam_r_errno | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic iconv_open | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic iconv_roundtrips | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic inet_ntop_v4mapped | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic inet_pton | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic inet_pton_empty_last_field | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic iswspace_null | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic lrand48_signextend | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic lseek_large | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic malloc_0 | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic mbc | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic mbsrtowcs_overflow | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic memmem_oob | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic memmem_oob_read | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic memstream | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic mkdtemp_failure | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic mkstemp_failure | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic printf_1e9_oob | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic printf_fmt_g_round | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic printf_fmt_g_zeros | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic printf_fmt_n | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_cancel | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_cancel_points | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_cond | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_cond_smasher | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_condattr_setclock | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_exit_cancel | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_once_deadlock | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_robust_detach | 0 | 0 | 0 | 0 | 0 |
| libctest dynamic pthread_rwlock_ebusy | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic pthread_tsd | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic putenv_doublefree | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic qsort | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic random | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regex_backref_0 | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regex_bracket_icase | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regex_ere_backref | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regex_escaped_high_byte | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regex_negated_range | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic regexec_nosub | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic rewind_clear_error | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic rlimit_open_files | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic scanf_bytes_consumed | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic scanf_match_literal_eof | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic scanf_nullbyte_char | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic search_hsearch | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic search_insque | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic search_lsearch | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic search_tsearch | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic sem_init | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic setjmp | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic setvbuf_unget | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic sigprocmask_internal | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic snprintf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic socket | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic sscanf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic sscanf_eof | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic sscanf_long | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic stat | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic statvfs | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strftime | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_memcpy | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_memmem | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_memset | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_strchr | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_strcspn | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic string_strstr | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strptime | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strtod | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strtod_simple | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strtof | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strtol | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strtold | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic strverscmp | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic swprintf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic syscall_sign_extend | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic tgmath | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic time | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic tls_get_new_dtv | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic tls_init | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic tls_local_exec | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic udiv | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic ungetc | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic uselocale_0 | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic utime | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic wcsncpy_read_overflow | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic wcsstr | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic wcsstr_false_negative | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic wcstol | 1 | 1 | 1 | 1 | 2 |
| libctest static argv | 1 | 1 | 1 | 1 | 2 |
| libctest static basename | 1 | 1 | 1 | 1 | 2 |
| libctest static clocale_mbfuncs | 1 | 1 | 1 | 1 | 2 |
| libctest static clock_gettime | 1 | 1 | 1 | 1 | 2 |
| libctest static crypt | 0 | 0 | 0 | 0 | 0 |
| libctest static daemon_failure | 1 | 1 | 1 | 1 | 2 |
| libctest static dirname | 1 | 1 | 1 | 1 | 2 |
| libctest static dn_expand_empty | 1 | 1 | 1 | 1 | 2 |
| libctest static dn_expand_ptr_0 | 1 | 1 | 1 | 1 | 2 |
| libctest static env | 1 | 1 | 1 | 1 | 2 |
| libctest static fdopen | 1 | 1 | 1 | 1 | 2 |
| libctest static fflush_exit | 1 | 1 | 1 | 1 | 2 |
| libctest static fgets_eof | 1 | 1 | 1 | 1 | 2 |
| libctest static fgetwc_buffering | 1 | 1 | 1 | 1 | 2 |
| libctest static fnmatch | 1 | 1 | 1 | 1 | 2 |
| libctest static fpclassify_invalid_ld80 | 1 | 1 | 1 | 1 | 2 |
| libctest static fscanf | 1 | 1 | 1 | 1 | 2 |
| libctest static ftello_unflushed_append | 1 | 1 | 1 | 1 | 2 |
| libctest static fwscanf | 1 | 1 | 1 | 1 | 2 |
| libctest static getpwnam_r_crash | 1 | 1 | 1 | 1 | 2 |
| libctest static getpwnam_r_errno | 1 | 1 | 1 | 1 | 2 |
| libctest static iconv_open | 1 | 1 | 1 | 1 | 2 |
| libctest static iconv_roundtrips | 1 | 1 | 1 | 1 | 2 |
| libctest static inet_ntop_v4mapped | 1 | 1 | 1 | 1 | 2 |
| libctest static inet_pton | 1 | 1 | 1 | 1 | 2 |
| libctest static inet_pton_empty_last_field | 1 | 1 | 1 | 1 | 2 |
| libctest static iswspace_null | 1 | 1 | 1 | 1 | 2 |
| libctest static lrand48_signextend | 1 | 1 | 1 | 1 | 2 |
| libctest static lseek_large | 1 | 1 | 1 | 1 | 2 |
| libctest static malloc_0 | 1 | 1 | 1 | 1 | 2 |
| libctest static mbc | 1 | 1 | 1 | 1 | 2 |
| libctest static mbsrtowcs_overflow | 1 | 1 | 1 | 1 | 2 |
| libctest static memmem_oob | 1 | 1 | 1 | 1 | 2 |
| libctest static memmem_oob_read | 1 | 1 | 1 | 1 | 2 |
| libctest static memstream | 1 | 1 | 1 | 1 | 2 |
| libctest static mkdtemp_failure | 1 | 1 | 1 | 1 | 2 |
| libctest static mkstemp_failure | 1 | 1 | 1 | 1 | 2 |
| libctest static pleval | 0 | 0 | 0 | 0 | 0 |
| libctest static printf_1e9_oob | 1 | 1 | 1 | 1 | 2 |
| libctest static printf_fmt_g_round | 1 | 1 | 1 | 1 | 2 |
| libctest static printf_fmt_g_zeros | 1 | 1 | 1 | 1 | 2 |
| libctest static printf_fmt_n | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_cancel | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_cancel_points | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_cancel_sem_wait | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_cond | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_cond_smasher | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_condattr_setclock | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_exit_cancel | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_once_deadlock | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_robust_detach | 0 | 0 | 0 | 0 | 0 |
| libctest static pthread_rwlock_ebusy | 1 | 1 | 1 | 1 | 2 |
| libctest static pthread_tsd | 1 | 1 | 1 | 1 | 2 |
| libctest static putenv_doublefree | 1 | 1 | 1 | 1 | 2 |
| libctest static qsort | 1 | 1 | 1 | 1 | 2 |
| libctest static random | 1 | 1 | 1 | 1 | 2 |
| libctest static regex_backref_0 | 1 | 1 | 1 | 1 | 2 |
| libctest static regex_bracket_icase | 1 | 1 | 1 | 1 | 2 |
| libctest static regex_ere_backref | 1 | 1 | 1 | 1 | 2 |
| libctest static regex_escaped_high_byte | 1 | 1 | 1 | 1 | 2 |
| libctest static regex_negated_range | 1 | 1 | 1 | 1 | 2 |
| libctest static regexec_nosub | 1 | 1 | 1 | 1 | 2 |
| libctest static rewind_clear_error | 1 | 1 | 1 | 1 | 2 |
| libctest static rlimit_open_files | 1 | 1 | 1 | 1 | 2 |
| libctest static scanf_bytes_consumed | 1 | 1 | 1 | 1 | 2 |
| libctest static scanf_match_literal_eof | 1 | 1 | 1 | 1 | 2 |
| libctest static scanf_nullbyte_char | 1 | 1 | 1 | 1 | 2 |
| libctest static search_hsearch | 1 | 1 | 1 | 1 | 2 |
| libctest static search_insque | 1 | 1 | 1 | 1 | 2 |
| libctest static search_lsearch | 1 | 1 | 1 | 1 | 2 |
| libctest static search_tsearch | 1 | 1 | 1 | 1 | 2 |
| libctest static setjmp | 1 | 1 | 1 | 1 | 2 |
| libctest static setvbuf_unget | 1 | 1 | 1 | 1 | 2 |
| libctest static sigprocmask_internal | 1 | 1 | 1 | 1 | 2 |
| libctest static snprintf | 1 | 1 | 1 | 1 | 2 |
| libctest static socket | 1 | 1 | 1 | 1 | 2 |
| libctest static sscanf | 1 | 1 | 1 | 1 | 2 |
| libctest static sscanf_eof | 1 | 1 | 1 | 1 | 2 |
| libctest static sscanf_long | 1 | 1 | 1 | 1 | 2 |
| libctest static stat | 1 | 1 | 1 | 1 | 2 |
| libctest static statvfs | 1 | 1 | 1 | 1 | 2 |
| libctest static strftime | 1 | 1 | 1 | 1 | 2 |
| libctest static string | 1 | 1 | 1 | 1 | 2 |
| libctest static string_memcpy | 1 | 1 | 1 | 1 | 2 |
| libctest static string_memmem | 1 | 1 | 1 | 1 | 2 |
| libctest static string_memset | 1 | 1 | 1 | 1 | 2 |
| libctest static string_strchr | 1 | 1 | 1 | 1 | 2 |
| libctest static string_strcspn | 1 | 1 | 1 | 1 | 2 |
| libctest static string_strstr | 1 | 1 | 1 | 1 | 2 |
| libctest static strptime | 1 | 1 | 1 | 1 | 2 |
| libctest static strtod | 1 | 1 | 1 | 1 | 2 |
| libctest static strtod_simple | 1 | 1 | 1 | 1 | 2 |
| libctest static strtof | 1 | 1 | 1 | 1 | 2 |
| libctest static strtol | 1 | 1 | 1 | 1 | 2 |
| libctest static strtold | 1 | 1 | 1 | 1 | 2 |
| libctest static strverscmp | 1 | 1 | 1 | 1 | 2 |
| libctest static swprintf | 1 | 1 | 1 | 1 | 2 |
| libctest static syscall_sign_extend | 1 | 1 | 1 | 1 | 2 |
| libctest static tgmath | 1 | 1 | 1 | 1 | 2 |
| libctest static time | 1 | 1 | 1 | 1 | 2 |
| libctest static tls_align | 1 | 1 | 1 | 1 | 2 |
| libctest static udiv | 1 | 1 | 1 | 1 | 2 |
| libctest static ungetc | 1 | 1 | 1 | 1 | 2 |
| libctest static uselocale_0 | 1 | 1 | 1 | 1 | 2 |
| libctest static utime | 1 | 1 | 1 | 1 | 2 |
| libctest static wcsncpy_read_overflow | 1 | 1 | 1 | 1 | 2 |
| libctest static wcsstr | 1 | 1 | 1 | 1 | 2 |
| libctest static wcsstr_false_negative | 1 | 1 | 1 | 1 | 2 |
| libctest static wcstol | 1 | 1 | 1 | 1 | 2 |
| 总分 |  | 215 |  | 215 | 430 |

### lmbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.9995622739716818 | 978.2374643 | 1.9992330083160974 | 3.9987952822877793 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.8606797179520869 | 127.244 | 1.9215424646384927 | 3.7822221825905795 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.9518161434029593 | 141.9106 | 1.9477128558402261 | 3.899528999243185 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.996744601309855 | 920010.2 | 1.9921522609205855 | 3.9888968622304404 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.8083818195307138 | 2004.3333 | 1.5201230753388173 | 3.328504894869531 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.9183239635052984 | 4409.188 | 1.7865064270337305 | 3.704830390539029 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.9070316066491828 | 56.05561 | 1.9267637975931402 | 3.833795404242323 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.92103230433943 | 18.84948 | 1.8713386257870244 | 3.792370930126454 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.9519401606140288 | 25.89064 | 1.9519247110152549 | 3.903864871629284 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.9395770903998208 | 29.54674 | 1.929433839401572 | 3.8690109298013926 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.9680148161980644 | 501.2352 | 1.97202311409893 | 3.9400379302969943 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.9444979547184171 | 16.8192 | 1.9430710140791476 | 3.8875689687975648 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.9816915202942225 | 425.2565 | 1.9826481194290975 | 3.96433963972332 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.9491034180060172 | 9.25013 | 1.9465196705343601 | 3.8956230885403773 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.9495423254854811 | 16.87553 | 1.9475394254284162 | 3.8970817509138973 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.4762125236041967 | 1037.403 | 1.476400224096422 | 2.952612747700619 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.875306165991039 | 187.0208 | 1.8681345582999005 | 3.7434407242909398 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.9705671489648098 | 40.77077 | 1.961001472378373 | 3.9315686213431826 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.9726426202898286 | 43.86385 | 1.9635234937197714 | 3.9361661140096 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.970659553831232 | 41.24 | 1.962172647914646 | 3.932832201745878 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.9748687046890598 | 47.74923 | 1.9667010337130044 | 3.9415697384020643 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.9708999677975676 | 41.58071 | 1.9620016108431049 | 3.9329015786406725 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.99986211692347 | 8703.026 | 1.9998150068723224 | 3.9996771237957924 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.9707618796310442 | 41.04231 | 1.9615031415142081 | 3.9322650211452523 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.9995935152126931 | 2952.14 | 1.9994512455371358 | 3.999044760749829 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0785967228857811 | 30703 | 1.1811223129033979 | 2.259719035789179 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.1498708010335918 | 23688 | 1.246492985971944 | 2.396363787005536 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.948649306400584 | 4109.0 | 1.9379411048917012 | 3.8865904112922856 |
| 总分 |  | 60.40643074363216 |  | 60.12479324811081 | 120.53122399174298 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.9994135370797617 | 978.2374643 | 1.99922932822805 | 3.9986428653078114 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.8605682727183073 | 127.244 | 1.9213037293586492 | 3.7818720020769563 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.9510255047896352 | 141.9106 | 1.9467333659360189 | 3.897758870725654 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.9976272002201714 | 920010.2 | 1.9965386253326323 | 3.9941658255528036 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.8546307642546278 | 2004.3333 | 1.845362844592763 | 3.699993608847391 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.9367570627516904 | 4409.188 | 1.9323064246750195 | 3.86906348742671 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.9055027676980056 | 56.05561 | 1.9250083979105748 | 3.8305111656085806 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.9314516899139924 | 18.84948 | 1.934427899337276 | 3.8658795892512687 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.9519478854134158 | 25.89064 | 1.9519633350121897 | 3.9039112204256057 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.9374042618576532 | 29.54674 | 1.9261847499927234 | 3.863589011850377 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.968683165108915 | 501.2352 | 1.972547817870732 | 3.941230982979647 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.9428094082952816 | 16.8192 | 1.94140625 | 3.8842156582952816 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.980962313333247 | 425.2565 | 1.982443772170443 | 3.9634060855036903 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.9488763941695955 | 9.25013 | 1.9463034573568154 | 3.895179851526411 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.947877192597803 | 16.87553 | 1.9458802182805517 | 3.8937574108783544 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.4762125236041967 | 1037.403 | 1.476400224096422 | 2.952612747700619 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.875640314654857 | 187.0208 | 1.8682061111737513 | 3.7438464258286084 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.9703218752061833 | 40.77077 | 1.9607561986197464 | 3.9310780738259297 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.9724146421255773 | 43.86385 | 1.9635234937197714 | 3.9359381358453485 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.970659553831232 | 41.24 | 1.9609602327837052 | 3.931619786614937 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.9746592772281355 | 47.74923 | 1.9667010337130044 | 3.94136031094114 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.9706594716636632 | 41.58071 | 1.961520618575296 | 3.932180090238959 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.9998609678978323 | 8703.026 | 1.9998138578466846 | 3.999674825744517 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.9705182286279694 | 41.04231 | 1.9610158395080588 | 3.9315340681360285 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.9995901278394657 | 2952.14 | 1.9994410834174532 | 3.999031211256919 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0423268870867124 | 30703 | 1.1517571002320697 | 2.1940839873187823 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.123251165889407 | 23688 | 1.2243868897547558 | 2.347638055644163 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.948649306400584 | 4109.0 | 1.9374543684594792 | 3.8861036748600633 |
| 总分 |  | 60.410301762257916 |  | 60.59957726795463 | 121.00987903021255 |

### ltp-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| abort01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| abs01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| accept01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| accept02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| access01 | 199 | 199 | 199 | 199 | 199 | 199 | 398 |
| access02 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| access03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| access04 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| acct01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| acct02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| adjtimex01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| adjtimex03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| alarm02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| alarm03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| alarm06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| asapi_02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| asapi_03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| bind01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| bind02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| bind03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capget01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| capget02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| capset01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capset03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chdir01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| chdir04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| chmod01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| chmod03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| chmod05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chmod06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| chown01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| chroot02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| chroot03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| clock_adjtime01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| clock_adjtime02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| clock_getres01 | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| clock_gettime01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| clock_gettime02 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| clock_gettime04 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| clock_nanosleep02 | 6 | 7 | 6 | 4 | 7 | 4 | 10 |
| clock_nanosleep04 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| clock_settime01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| clock_settime02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| clock_settime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| clone02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| clone03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone302 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| close01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| close02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| close_range01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| close_range02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| confstr01 | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| connect01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| copy_file_range01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| cp_tests.sh | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| cpio_tests.sh | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| crash01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| creat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| creat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| creat05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat06 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| creat08 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| diotest1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| dirtypipe | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup07 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| dup201 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| dup203 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup204 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup205 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup206 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup207 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup3_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup3_02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_create1_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_create1_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_ctl01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_ctl02 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_ctl03 | 256 | 256 | 256 | 256 | 256 | 256 | 512 |
| epoll_ctl04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_ctl05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_pwait01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| epoll_pwait02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_pwait04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_pwait05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_wait02 | 5 | 7 | 5 | 6 | 7 | 6 | 11 |
| epoll_wait03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| epoll_wait04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_wait07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| eventfd01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| eventfd2_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| execl01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execle01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execlp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execv01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve03 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| execve05 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| execve06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execvp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| exit02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit_group01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| faccessat01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| faccessat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| faccessat201 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| faccessat202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fallocate01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fallocate02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fallocate03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| fallocate05 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fanotify08 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fchdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmod01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| fchmod03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmod04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmodat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fchown01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchown03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchown05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fchownat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fchownat02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl04_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl05_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl09_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl12_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl13 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fcntl13_64 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fcntl14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl14_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl15 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fcntl15_64 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fcntl17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl17_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl18_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl27 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fcntl27_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fcntl29 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fcntl31 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl31_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl34 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl34_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl36 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fcntl36_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fdatasync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fdatasync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fgetxattr01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| fgetxattr03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| flistxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| flistxattr02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| flistxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| flock01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock04 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| flock06 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fork01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fork03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fork07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fork10 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fork_procs | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fpathconf01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| fremovexattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fremovexattr02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fs_bind01.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind03.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind04.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind05.sh | 38 | 38 | 38 | 38 | 38 | 38 | 76 |
| fs_bind06.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind07.sh | 39 | 39 | 39 | 39 | 39 | 39 | 78 |
| fs_bind08.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind09.sh | 40 | 40 | 40 | 40 | 40 | 40 | 80 |
| fs_bind10.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind11.sh | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| fs_bind12.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind15.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind16.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind17.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind18.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind19.sh | 36 | 36 | 36 | 36 | 36 | 36 | 72 |
| fs_bind20.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind21.sh | 33 | 33 | 33 | 33 | 33 | 33 | 66 |
| fs_bind22.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind23.sh | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| fs_bind24.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move01.sh | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fs_bind_move02.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move03.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move04.sh | 21 | 21 | 21 | 21 | 21 | 21 | 42 |
| fs_bind_move05.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move06.sh | 24 | 24 | 24 | 24 | 24 | 24 | 48 |
| fs_bind_move07.sh | 25 | 25 | 25 | 25 | 25 | 25 | 50 |
| fs_bind_move08.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_move09.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_move10.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move11.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_move12.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move13.sh | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| fs_bind_move14.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move15.sh | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| fs_bind_move16.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_move17.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_move18.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move19.sh | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fs_bind_move20.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move21.sh | 17 | 17 | 17 | 17 | 17 | 17 | 34 |
| fs_bind_move22.sh | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| fs_bind_rbind01.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind03.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind04.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind05.sh | 38 | 38 | 38 | 38 | 38 | 38 | 76 |
| fs_bind_rbind06.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_rbind07.sh | 39 | 39 | 39 | 39 | 39 | 39 | 78 |
| fs_bind_rbind08.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind09.sh | 40 | 40 | 40 | 40 | 40 | 40 | 80 |
| fs_bind_rbind10.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind11.sh | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| fs_bind_rbind12.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind13.sh | 24 | 24 | 24 | 24 | 24 | 24 | 48 |
| fs_bind_rbind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind_rbind15.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind16.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind_rbind17.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind18.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind19.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind20.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind25.sh | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| fs_bind_rbind26.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind_rbind27.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind28.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind_rbind29.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind30.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind_rbind31.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind32.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind_rbind33.sh | 33 | 33 | 33 | 33 | 33 | 33 | 66 |
| fs_bind_rbind37.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind38.sh | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| fs_bind_rbind39.sh | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| fs_bind_regression.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fsconfig02 | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fsconfig03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fsetxattr01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| fsopen02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fspick02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fstat02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fstat02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fstat03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstat03_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fstatfs01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs01_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fsx-linux | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fsync01 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| fsync02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| ftest01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftruncate01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| ftruncate01_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| ftruncate03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| ftruncate03_64 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| futex_cmp_requeue01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| futex_cmp_requeue02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| futex_wait01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| futex_wait02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait05 | 6 | 7 | 6 | 6 | 7 | 6 | 12 |
| futex_wait_bitset01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| futex_wake01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| futex_wake03 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| generate_lvm_runfile.sh | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getcwd01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| getcwd02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getcwd03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getdomainname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid01_16 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid02_16 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| geteuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| geteuid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getgid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getgid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getgroups01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getgroups03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| gethostname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getitimer01 | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| getitimer02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getpagesize01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getpeername01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| getpgid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpgrp01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpid01 | 100 | 100 | 100 | 100 | 100 | 100 | 200 |
| getpid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getppid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getppid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getpriority01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getpriority02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom03 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| getrandom04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getrandom05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getresgid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresgid02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresgid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getrlimit01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| getrlimit02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getrlimit03 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| getrusage01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getrusage04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getsid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsockname01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| getsockopt01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| getsockopt02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| gettid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| gettid02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| gettimeofday01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| gettimeofday02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getxattr01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| inode01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| inode02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| inotify_init1_01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| inotify_init1_02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| ioctl01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| ioctl05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| ioctl_ns07 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| kill03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| kill05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| kill06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| kill07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lchown01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| leapsec01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lftest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lgetxattr01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| lgetxattr02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| link02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| link05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| link08 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| listen01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| listxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| listxattr02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| listxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llistxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| llistxattr02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| llistxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llseek02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llseek03 | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| ln_tests.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| lremovexattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lseek01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| lseek07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| lstat01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lstat01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| madvise01 | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| madvise03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| madvise05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mem02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| memcmp01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| memcpy01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| memset01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mesgq_nstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mincore01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mkdir02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir09 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| mkdir_tests.sh | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| mkdirat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mkdirat02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| mknod01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| mknod02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mknod03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod09 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mknodat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mlock01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| mlock03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mmap02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap06 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| mmap08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap09 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| mmap11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mmap15 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap17 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap19 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap20 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmapstress01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmapstress04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mount01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mount05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mprotect01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mq_notify02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mremap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mremap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msgctl01 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| msgctl02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| msgctl03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| msgctl12 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| msgget01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| msgget02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| msgrcv01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| msgrcv08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| msgsnd01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| msgsnd02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| msync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mtest01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| munmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| munmap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nanosleep01 | 6 | 7 | 6 | 4 | 7 | 4 | 10 |
| nanosleep02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| nanosleep04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| newuname01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nextafter01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nptl01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| open01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| open03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| open07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| open09 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| open10 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| open12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| open_tree02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| openat01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| openat02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| openat201 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| openat203 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| page01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| page02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pathconf01 | 17 | 17 | 17 | 17 | 17 | 17 | 34 |
| pause01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pause03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pidfd_open01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pidfd_open02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pidfd_open03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| pipe04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| pipe08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe10 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe11 | 70 | 70 | 70 | 70 | 70 | 70 | 140 |
| pipe12 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| pipe14 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe2_01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| pipe2_02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe2_04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| poll01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| poll02 | 6 | 7 | 6 | 3 | 7 | 3 | 9 |
| posix_fadvise01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| posix_fadvise01_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| posix_fadvise03 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| posix_fadvise03_64 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| ppoll01 | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| prctl01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| prctl05 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| pread01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pread01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pread02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| preadv01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| preadv01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| proc01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pselect01 | 6 | 7 | 6 | 7 | 7 | 7 | 13 |
| pselect01_64 | 5 | 7 | 5 | 5 | 7 | 5 | 10 |
| pselect02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect02_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pselect03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| ptem01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pth_str02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pwrite01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| pwrite03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwritev01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pwritev01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| read01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| read04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readlink01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| readv01 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| readv02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| reboot01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| reboot02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| recv01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| recvfrom01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| removexattr01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| removexattr02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rename01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| rename03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| rename04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename08 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| rename10 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| rename13 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| rename14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rmdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rt_sigaction01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigaction02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigaction03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigprocmask01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigprocmask02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigsuspend01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sbrk02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sched_yield01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| semctl01 | 13 | 13 | 13 | 13 | 13 | 13 | 26 |
| semctl02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| semctl04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| semctl05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| semctl06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| semctl07 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| semctl09 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| semget01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| semget02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| semop01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| semop03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| semop04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile04 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| sendfile04_64 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| sendfile05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile05_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile07_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| set_tid_address01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setegid01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setegid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setfsgid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setfsgid02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setfsgid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setfsuid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setfsuid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setfsuid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setgroups01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgroups02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setitimer01 | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| setitimer02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgid02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgid03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgrp01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setpgrp02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setregid01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| setregid02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| setregid03 | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| setregid04 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| setresgid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setresgid02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| setresgid03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setresgid04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setresuid01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| setresuid02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setresuid03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setresuid04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setresuid05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setreuid01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| setreuid02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| setreuid03 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| setreuid04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setreuid05 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| setreuid06 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setreuid07 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setrlimit04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setrlimit05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setsid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setsockopt01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| setsockopt04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| settimeofday01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| settimeofday02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setxattr01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| shmat01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| shmat02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| shmat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmat04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmctl08 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| shmdt01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmdt02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmem_2nstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmget04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| shmnstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmt02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigaction02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigaltstack01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sighold02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| signal02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| signal03 | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| signal04 | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| signal05 | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| signalfd01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| signalfd4_01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| signalfd4_02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigprocmask01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigsuspend01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sigwait01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| socket02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| socketpair02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| splice01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice08 | 36 | 36 | 36 | 36 | 36 | 36 | 72 |
| splice09 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| stat01 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| stat01_64 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| stat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| stat02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| statfs01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| statfs02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| statfs03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statvfs01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| statvfs02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| statx02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| statx03 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| stream01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| string01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| symlink01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| symlink02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| symlink04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sysinfo01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sysinfo02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| syslog12 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| tgkill01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| thp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| time01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_delete01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| timer_delete02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| timer_getoverrun01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_gettime01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| timer_settime01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| timer_settime02 | 48 | 48 | 48 | 48 | 48 | 48 | 96 |
| timer_settime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| timerfd02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| timerfd_create01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| times01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| tkill01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| umask01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| uname01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| uname02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| unlink05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| utime01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| utime04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| utsname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| vfork01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| vfork02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| wait01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait401 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| wait402 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait403 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| waitid05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| waitid06 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| waitid07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid08 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| waitid09 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid10 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid11 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitpid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| waitpid04 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| waitpid06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid09 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| waitpid10 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid11 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid13 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| write03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| write06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| writetest | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| writev02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev07 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| 总分 |  |  | 5213 |  |  | 5208 | 10421 |

### ltp-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| abort01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| abs01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| accept01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| accept02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| access01 | 199 | 199 | 199 | 199 | 199 | 199 | 398 |
| access02 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| access03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| access04 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| acct01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| acct02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| adjtimex01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| adjtimex03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| alarm02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| alarm03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| alarm06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| asapi_02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| asapi_03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| bind01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| bind02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| bind03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capget01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| capget02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| capset01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capset03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chdir01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| chdir04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| chmod01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| chmod03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| chmod05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chmod06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| chown01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| chroot02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| chroot03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| clock_adjtime01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| clock_adjtime02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| clock_getres01 | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| clock_gettime01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| clock_gettime02 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| clock_gettime04 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| clock_nanosleep02 | 6 | 7 | 6 | 4 | 7 | 4 | 10 |
| clock_nanosleep04 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| clock_settime01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| clock_settime02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| clock_settime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| clone02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| clone03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| clone302 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| close01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| close02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| close_range01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| close_range02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| confstr01 | 32 | 32 | 32 | 36 | 36 | 36 | 68 |
| connect01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| copy_file_range01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| cp_tests.sh | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| cpio_tests.sh | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| crash01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| creat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| creat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| creat05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat06 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| creat08 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| diotest1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| diotest6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| dirtypipe | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup07 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| dup201 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| dup203 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup204 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| dup205 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup206 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| dup207 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup3_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| dup3_02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_create1_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_create1_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_ctl01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_ctl02 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_ctl03 | 256 | 256 | 256 | 256 | 256 | 256 | 512 |
| epoll_ctl04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_ctl05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_pwait01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| epoll_pwait02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_pwait04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| epoll_pwait05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| epoll_wait02 | 4 | 7 | 4 | 6 | 7 | 6 | 10 |
| epoll_wait03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| epoll_wait04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_wait07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| eventfd01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| eventfd2_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| execl01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execle01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execlp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execv01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve03 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| execve05 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| execve06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execvp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| exit02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit_group01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| faccessat01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| faccessat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| faccessat201 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| faccessat202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fallocate01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fallocate02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fallocate03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| fallocate05 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fanotify08 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fchdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmod01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| fchmod03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmod04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchmodat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fchown01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchown03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fchown05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fchownat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fchownat02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl04_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl05_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fcntl08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl09_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl12_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl13 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fcntl13_64 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fcntl14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl14_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl15 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fcntl15_64 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fcntl17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl17_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl18_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl27 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fcntl27_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fcntl29 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fcntl31 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl31_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl34 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl34_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl36 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fcntl36_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fdatasync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fdatasync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fgetxattr01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| fgetxattr03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| flistxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| flistxattr02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| flistxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| flock01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| flock04 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| flock06 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| fork01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fork03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fork07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fork09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fork10 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fork_procs | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fpathconf01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| fremovexattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fremovexattr02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fs_bind01.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind03.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind04.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind05.sh | 38 | 38 | 38 | 38 | 38 | 38 | 76 |
| fs_bind06.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind07.sh | 39 | 39 | 39 | 39 | 39 | 39 | 78 |
| fs_bind08.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind09.sh | 40 | 40 | 40 | 40 | 40 | 40 | 80 |
| fs_bind10.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind11.sh | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| fs_bind12.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind15.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind16.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind17.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind18.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind19.sh | 36 | 36 | 36 | 36 | 36 | 36 | 72 |
| fs_bind20.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind21.sh | 33 | 33 | 33 | 33 | 33 | 33 | 66 |
| fs_bind22.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind23.sh | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| fs_bind24.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move01.sh | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fs_bind_move02.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move03.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move04.sh | 21 | 21 | 21 | 21 | 21 | 21 | 42 |
| fs_bind_move05.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move06.sh | 24 | 24 | 24 | 24 | 24 | 24 | 48 |
| fs_bind_move07.sh | 25 | 25 | 25 | 25 | 25 | 25 | 50 |
| fs_bind_move08.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_move09.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_move10.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move11.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_move12.sh | 27 | 27 | 27 | 27 | 27 | 27 | 54 |
| fs_bind_move13.sh | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| fs_bind_move14.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move15.sh | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| fs_bind_move16.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_move17.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_move18.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_move19.sh | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fs_bind_move20.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move21.sh | 17 | 17 | 17 | 17 | 17 | 17 | 34 |
| fs_bind_move22.sh | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| fs_bind_rbind01.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind03.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind04.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind05.sh | 38 | 38 | 38 | 38 | 38 | 38 | 76 |
| fs_bind_rbind06.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_rbind07.sh | 39 | 39 | 39 | 39 | 39 | 39 | 78 |
| fs_bind_rbind08.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind09.sh | 40 | 40 | 40 | 40 | 40 | 40 | 80 |
| fs_bind_rbind10.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind11.sh | 44 | 44 | 44 | 44 | 44 | 44 | 88 |
| fs_bind_rbind12.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind13.sh | 24 | 24 | 24 | 24 | 24 | 24 | 48 |
| fs_bind_rbind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind_rbind15.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind16.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind_rbind17.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind18.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind19.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind20.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind_rbind25.sh | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| fs_bind_rbind26.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind_rbind27.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind28.sh | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| fs_bind_rbind29.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind30.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind_rbind31.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind32.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind_rbind33.sh | 33 | 33 | 33 | 33 | 33 | 33 | 66 |
| fs_bind_rbind37.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind38.sh | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| fs_bind_rbind39.sh | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| fs_bind_regression.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fsconfig02 | 26 | 26 | 26 | 26 | 26 | 26 | 52 |
| fsconfig03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fsetxattr01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| fsopen02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fspick02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fstat02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fstat02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fstat03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstat03_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fstatfs01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs01_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fstatfs02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| fsx-linux | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fsync01 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| fsync02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| ftest01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftest08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ftruncate01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| ftruncate01_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| ftruncate03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| ftruncate03_64 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| futex_cmp_requeue01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| futex_cmp_requeue02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| futex_wait01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| futex_wait02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait05 | 6 | 7 | 6 | 7 | 7 | 7 | 13 |
| futex_wait_bitset01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| futex_wake01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| futex_wake03 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| generate_lvm_runfile.sh | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getcwd01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| getcwd02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getcwd03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getdomainname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid01_16 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getegid02_16 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| geteuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| geteuid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getgid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getgid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getgroups01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getgroups03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| gethostname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getitimer01 | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| getitimer02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getpagesize01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getpeername01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| getpgid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpgrp01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpid01 | 100 | 100 | 100 | 100 | 100 | 100 | 200 |
| getpid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getppid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getppid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getpriority01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| getpriority02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| getrandom03 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| getrandom04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getrandom05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getresgid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresgid02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresgid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getresuid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getrlimit01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| getrlimit02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getrlimit03 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| getrusage01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getrusage04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getsid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsockname01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| getsockopt01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| getsockopt02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| gettid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| gettid02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| gettimeofday01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| gettimeofday02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getxattr01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| inode01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| inode02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| inotify_init1_01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| inotify_init1_02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| ioctl01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| ioctl05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| ioctl_ns07 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| kill03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| kill05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| kill06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| kill07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lchown01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| leapsec01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lftest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lgetxattr01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| lgetxattr02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| link02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| link05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| link08 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| listen01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| listxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| listxattr02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| listxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llistxattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| llistxattr02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| llistxattr03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llseek02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llseek03 | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| ln_tests.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| lremovexattr01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lseek01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| lseek07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| lstat01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lstat01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| madvise01 | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| madvise03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| madvise05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mem02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| memcmp01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| memcpy01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| memset01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mesgq_nstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mincore01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mkdir02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mkdir09 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| mkdir_tests.sh | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| mkdirat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mkdirat02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| mknod01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| mknod02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mknod03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mknod09 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mknodat01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mlock01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| mlock03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mmap02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap06 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| mmap08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap09 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| mmap11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mmap15 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap17 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap19 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap20 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmapstress01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmapstress04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mount01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mount05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mprotect01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mq_notify02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| mremap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mremap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msgctl01 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| msgctl02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| msgctl03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| msgctl12 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| msgget01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| msgget02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| msgrcv01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| msgrcv08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| msgsnd01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| msgsnd02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| msync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mtest01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| munmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| munmap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nanosleep01 | 6 | 7 | 6 | 5 | 7 | 5 | 11 |
| nanosleep02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| nanosleep04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| newuname01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nextafter01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nptl01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| open01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| open03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| open07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| open09 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| open10 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| open12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| open_tree02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| openat01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| openat02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| openat201 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| openat203 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| page01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| page02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pathconf01 | 17 | 17 | 17 | 17 | 17 | 17 | 34 |
| pause01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pause03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pidfd_open01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pidfd_open02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pidfd_open03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| pipe04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| pipe08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pipe10 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe11 | 70 | 70 | 70 | 70 | 70 | 70 | 140 |
| pipe12 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| pipe14 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe2_01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| pipe2_02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pipe2_04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| poll01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| poll02 | 6 | 7 | 6 | 5 | 7 | 5 | 11 |
| posix_fadvise01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| posix_fadvise01_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| posix_fadvise03 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| posix_fadvise03_64 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| ppoll01 | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
| prctl01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| prctl05 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| pread01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pread01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pread02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| preadv01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| preadv01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| proc01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pselect01 | 5 | 7 | 5 | 5 | 7 | 5 | 10 |
| pselect01_64 | 5 | 7 | 5 | 5 | 7 | 5 | 10 |
| pselect02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect02_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pselect03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| ptem01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pth_str02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pwrite01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| pwrite03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwritev01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pwritev01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| read01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| read04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readlink01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| readv01 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| readv02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| reboot01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| reboot02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| recv01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| recvfrom01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| removexattr01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| removexattr02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rename01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| rename03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| rename04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rename08 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| rename10 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| rename13 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| rename14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rmdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| rt_sigaction01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigaction02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigaction03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigprocmask01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigprocmask02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rt_sigsuspend01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sbrk02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sched_yield01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| semctl01 | 13 | 13 | 13 | 13 | 13 | 13 | 26 |
| semctl02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| semctl04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| semctl05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| semctl06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| semctl07 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| semctl09 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| semget01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| semget02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| semop01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| semop03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| semop04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile04 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| sendfile04_64 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| sendfile05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile05_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile07_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| set_tid_address01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setegid01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setegid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setfsgid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setfsgid02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setfsgid03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setfsuid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setfsuid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setfsuid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setgroups01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setgroups02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setitimer01 | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| setitimer02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgid02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgid03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setpgrp01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setpgrp02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setregid01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| setregid02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| setregid03 | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| setregid04 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| setresgid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setresgid02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| setresgid03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setresgid04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setresuid01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| setresuid02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setresuid03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setresuid04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setresuid05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setreuid01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| setreuid02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| setreuid03 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| setreuid04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setreuid05 | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| setreuid06 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setreuid07 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setrlimit04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setrlimit05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setsid01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setsockopt01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| setsockopt04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| settimeofday01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| settimeofday02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| setxattr01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| shmat01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| shmat02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| shmat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmat04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmctl08 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| shmdt01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmdt02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmem_2nstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmget04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| shmnstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmt02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigaction02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigaltstack01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sighold02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| signal02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| signal03 | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| signal04 | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| signal05 | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| signalfd01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| signalfd4_01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| signalfd4_02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigprocmask01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sigsuspend01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sigwait01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| socket02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| socketpair02 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| splice01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| splice08 | 36 | 36 | 36 | 36 | 36 | 36 | 72 |
| splice09 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| stat01 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| stat01_64 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| stat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| stat02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| statfs01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| statfs02_64 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| statfs03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statfs03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| statvfs01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| statvfs02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| statx02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| statx03 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| stream01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stream05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| string01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| symlink01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| symlink02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| symlink04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sysinfo01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sysinfo02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| syslog12 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| tgkill01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| thp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| time01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_delete01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| timer_delete02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| timer_getoverrun01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_gettime01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| timer_settime01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| timer_settime02 | 48 | 48 | 48 | 48 | 48 | 48 | 96 |
| timer_settime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| timerfd02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| timerfd_create01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| times01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| tkill01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| umask01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| uname01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| uname02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| unlink05 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| utime01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| utime04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| utime07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| utsname01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| vfork01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| vfork02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| wait01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait401 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| wait402 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| wait403 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| waitid05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| waitid06 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| waitid07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid08 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| waitid09 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitid10 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitid11 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| waitpid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| waitpid04 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| waitpid06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid07 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid09 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| waitpid10 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid11 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| waitpid13 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| write03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| write05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| write06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| writetest | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| writev02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev07 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| 总分 |  |  | 5211 |  |  | 5214 | 10425 |

### lua-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua file_io.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua max_min.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua random.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua remove.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua round_num.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua sin30.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua sort.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua strings.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| 总分 |  |  | 9 |  |  | 9 | 18 |

### lua-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua file_io.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua max_min.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua random.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua remove.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua round_num.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua sin30.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua sort.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lua strings.lua | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| 总分 |  |  | 9 |  |  | 9 | 18 |

### netperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.9178276174785431 | 390.53 | 1.9280302820885649 | 3.845857899567108 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.9014094003013442 | 2017.98 | 1.9111260459198391 | 3.812535446221183 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.879680757973507 | 79.75 | 1.8795662876213775 | 3.7592470455948845 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.9015286078364513 | 2070.62 | 1.9157495818239596 | 3.817278189660411 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.8836520561854797 | 27.5 | 1.8945511714406227 | 3.7782032276261024 |
| 总分 |  | 9.484098439775325 |  | 9.529023368894364 | 19.013121808669688 |

### netperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.9200447960428797 | 390.53 | 1.9286045967429377 | 3.848649392785817 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.9015572931987514 | 2017.98 | 1.9099613695644997 | 3.811518662763251 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.8709713952886358 | 79.75 | 1.8735572044647388 | 3.744528599753375 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.9019461878906179 | 2070.62 | 1.9148743559932708 | 3.816820543883889 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.8848505150322419 | 27.5 | 1.8937526561835953 | 3.7786031712158374 |
| 总分 |  | 9.479370187453128 |  | 9.520750182949042 | 19.00012037040217 |
