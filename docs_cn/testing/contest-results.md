# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-18 18:08:29 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-18 18:43:59.296926+08:00 |
| 评测结束 | 2026-12-18 20:51:05.243389+08:00 |
| 源码版本 | `ccf20b7197375bb5be2d54bd2aafa291ce5c473c` |
| 内核版本 | 实际加载的 ELF 哈希未核实 |
| LTP 覆盖 | RV、LA 串口均显示竞赛清单请求 617 项。两份日志均在 musl 第 446 项 `rt_sigaction03` 输出期间达到 1 MB 上限被截断，后续结果以平台评分为准。 |
| LTP 明细 | musl：RV、LA 各有 613 项评分；glibc：RV 605 项、LA 206 项。`-` 表示平台未列出该架构的结果，不计作零分。 |
| 总分口径 | 总分按平台公布值记录，与分项之和不同。 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 92 | 92 | 92 | 92 | 368 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 3.0 | 4.0 | 0.0 | 4.0 | 11.0 |
| iozone | 20.0 | 20.0 | 20.0 | 20.0 | 80.0 |
| iperf | 6.0 | 6.0 | 6.0 | 6.0 | 24.0 |
| libcbench | 29.403504847231353 | 28.346960887372152 | 28.95894142112484 | 27.0 | 113.70940715572834 |
| libctest | - | - | 215 | 215 | 430 |
| lmbench | 11.840281375948155 | 0.0 | 40.16656267417566 | 35.89988674383243 | 87.90673079395626 |
| ltp | 1184 | 3071 | 3899 | 3901 | 12055 |
| lua | 9 | 9 | 9 | 9 | 36 |
| netperf | 5.0 | 5.0 | 5.0 | 5.0 | 20.0 |
| 总分 | 1414.2437862231795 | 3289.346960887372 | 4369.1255040953 | 4368.899886743832 | 2180.6544072934817 |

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
| test_mount | 0 | 5 | 0 | 0 | 5 | 0 | 0 |
| test_munmap | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_open | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_openat | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_pipe | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_read | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_sleep | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_times | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| test_umount | 0 | 5 | 0 | 0 | 5 | 0 | 0 |
| test_uname | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_unlink | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_wait | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_waitpid | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_write | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_yield | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| 总分 |  |  | 92 |  |  | 92 | 184 |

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
| test_mount | 0 | 5 | 0 | 0 | 5 | 0 | 0 |
| test_munmap | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_open | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_openat | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_pipe | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_read | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| test_sleep | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_times | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| test_umount | 0 | 5 | 0 | 0 | 5 | 0 | 0 |
| test_uname | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_unlink | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_wait | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_waitpid | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| test_write | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| test_yield | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| 总分 |  |  | 92 |  |  | 92 | 184 |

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
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.0 | 1862.0 | 1.0 | 2.0 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.0 | 1558.125 | 1.0 | 2.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 1.0 | 2.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 0.0 | 1.0 |
| 总分 |  | 4.0 |  | 3.0 | 7.0 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.0 | 1862.0 | 0.0 | 1.0 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.0 | 1558.125 | 0.0 | 1.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 0.0 | 1.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 0.0 | 1.0 |
| 总分 |  | 4.0 |  | 0.0 | 4.0 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 435.18 | 7123.18 | 1.0 | 491.31 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 101.69 | 3204.25 | 1.0 | 129.58 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 609.59 | 14183.61 | 1.0 | 610.18 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 136.26 | 3724.0 | 1.0 | 149.05 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 145.88 | 3609.25 | 1.0 | 120.46 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 428.59 | 8305.9 | 1.0 | 442.13 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 270.44 | 3401.72 | 1.0 | 113.06 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 242.86 | 11082.03 | 1.0 | 230.41 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 228.86 | 7140.81 | 1.0 | 156.23 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 400.9 | 7196.32 | 1.0 | 467.89 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 327.51 | 3331.39 | 1.0 | 125.04 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 571.8 | 10743.42 | 1.0 | 633.71 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 599.15 | 4906.05 | 1.0 | 217.82 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 124.62 | 3468.09 | 1.0 | 122.64 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 129.94 | 7004.64 | 1.0 | 416.84 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 218.02 | 11848.11 | 1.0 | 130.29 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 144.39 | 3524.04 | 1.0 | 121.99 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 711.07 | 13064.75 | 1.0 | 558.29 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 698.31 | 13135.64 | 1.0 | 609.7 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 344.85 | 7471.07 | 1.0 | 370.57 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 458.0 | 7123.18 | 1.0 | 418.77 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 147.87 | 3204.25 | 1.0 | 138.24 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 277.26 | 14183.61 | 1.0 | 1397.52 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 211.54 | 3724.0 | 1.0 | 139.06 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 67.64 | 3609.25 | 1.0 | 152.27 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 578.15 | 8305.9 | 1.0 | 462.26 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 175.26 | 3401.72 | 1.0 | 39.75 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 296.2 | 11082.03 | 1.0 | 288.42 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 101.09 | 7140.81 | 1.0 | 152.47 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 514.24 | 7196.32 | 1.0 | 424.33 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 35.75 | 3331.39 | 1.0 | 240.05 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 1098.06 | 10743.42 | 1.0 | 481.27 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 195.38 | 4906.05 | 1.0 | 582.47 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 18.7 | 3468.09 | 1.0 | 136.57 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 153.75 | 7004.64 | 1.0 | 348.43 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 593.02 | 11848.11 | 1.0 | 402.95 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 138.35 | 3524.04 | 1.0 | 173.94 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 763.19 | 13064.75 | 1.0 | 633.52 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 758.18 | 13135.64 | 1.0 | 392.51 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 324.36 | 7471.07 | 1.0 | 418.53 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 1.0 | 393.0 | 1.0 | 2.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 1.0 | 2.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 6.0 |  | 6.0 | 12.0 |

### iperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 1.0 | 393.0 | 1.0 | 2.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 1.0 | 2.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 6.0 |  | 6.0 | 12.0 |

### libcbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.0 | 0.118578071 | 1.0 | 2.0 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.0 | 0.107088632 | 1.0 | 2.0 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.0 | 0.36015349 | 1.0 | 2.0 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.0 | 0.384919462 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0 | 0.096989785 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.0 | 0.09632549 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.0 | 0.014186324 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.0 | 0.010810043 | 1.0 | 2.0 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.938971307028755 | 2.938971307028755 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9833026300000818 | 2.9833026300000816 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0 | 1.006433722 | 1.0 | 2.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.093045833861465 | 2.0930458338614653 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.3113436817904396 | 0.083251251 | 1.0 | 2.3113436817904396 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.0 | 0.767822967 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.0 | 0.765147171 | 1.0 | 2.0 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.0 | 2.0 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.1911877293301534 | 0.036977802 | 1.0 | 2.1911877293301534 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.8444294762515603 | 0.109599811 | 1.3881850763410533 | 3.2326145525926133 |
| 总分 |  | 28.346960887372152 |  | 29.403504847231353 | 57.75046573460351 |

### libcbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.0 | 0.118578071 | 1.0 | 2.0 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.0 | 0.107088632 | 1.0 | 2.0 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.0 | 0.36015349 | 1.0 | 2.0 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.0 | 0.384919462 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0 | 0.096989785 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.0 | 0.09632549 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.0 | 0.014186324 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.0 | 0.010810043 | 1.0 | 2.0 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9728482995617769 | 2.972848299561777 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9860931215630646 | 2.986093121563065 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0 | 1.006433722 | 1.0 | 2.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.0 | 2.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.0 | 0.083251251 | 1.0 | 2.0 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.0 | 0.767822967 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.0 | 0.765147171 | 1.0 | 2.0 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.0 | 2.0 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.0 | 0.036977802 | 1.0 | 2.0 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.0 | 0.109599811 | 1.0 | 2.0 |
| 总分 |  | 27.0 |  | 28.95894142112484 | 55.95894142112484 |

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
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 0.0 | 978.2374643 | 0.0 | 0.0 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 0.0 | 127.244 | 0.0 | 0.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 0.0 | 141.9106 | 1.0 | 1.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 0.0 | 920010.2 | 0.0 | 0.0 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 0.0 | 2004.3333 | 0.0 | 0.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 0.0 | 4409.188 | 0.0 | 0.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 0.0 | 56.05561 | 1.0 | 1.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 0.0 | 18.84948 | 1.0497668901211066 | 1.0497668901211066 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 0.0 | 25.89064 | 1.0 | 1.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 0.0 | 29.54674 | 1.0 | 1.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 0.0 | 501.2352 | 1.6673866879261472 | 1.6673866879261472 |
| lmbench Simple read:(microseconds) | 16.8192 | 0.0 | 16.8192 | 1.0 | 1.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 0.0 | 425.2565 | 1.8078362117921771 | 1.8078362117921771 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 0.0 | 9.25013 | 1.219837991466066 | 1.219837991466066 |
| lmbench Simple write:(microseconds) | 16.87553 | 0.0 | 16.87553 | 1.0954535946426573 | 1.0954535946426573 |
| lmbench bw_file_rd io_only | 71703.7 | 0.0 | 71703.7 | 0.0 | 0.0 |
| lmbench bw_file_rd open2close | 2637.494 | 0.0 | 2637.494 | 0.0 | 0.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 0.0 | 1037.403 | 0.0 | 0.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 0.0 | 187.0208 | 0.0 | 0.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 0.0 | 40.77077 | 0.0 | 0.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 0.0 | 43.86385 | 0.0 | 0.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 0.0 | 41.24 | 0.0 | 0.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 0.0 | 47.74923 | 0.0 | 0.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 0.0 | 41.58071 | 0.0 | 0.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 0.0 | 8703.026 | 0.0 | 0.0 |
| lmbench context switch 8:(microseconds) | 41.04231 | 0.0 | 41.04231 | 0.0 | 0.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 0.0 | 2952.14 | 0.0 | 0.0 |
| lmbench fs latency 0k create | 24573 | 0.0 | 24573 | 0.0 | 0.0 |
| lmbench fs latency 0k remove | 30703 | 0.0 | 30703 | 0.0 | 0.0 |
| lmbench fs latency 10k create | 11723 | 0.0 | 11723 | 0.0 | 0.0 |
| lmbench fs latency 10k remove | 23688 | 0.0 | 23688 | 0.0 | 0.0 |
| lmbench fs latency 1k create | 15130 | 0.0 | 15130 | 0.0 | 0.0 |
| lmbench fs latency 1k remove | 255558 | 0.0 | 255558 | 0.0 | 0.0 |
| lmbench fs latency 4k create | 13265 | 0.0 | 13265 | 0.0 | 0.0 |
| lmbench fs latency 4k remove | 126595 | 0.0 | 126595 | 0.0 | 0.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 0.0 | 4109.0 | 0.0 | 0.0 |
| 总分 |  | 0.0 |  | 11.840281375948155 | 11.840281375948155 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.0 | 978.2374643 | 1.0696132245852281 | 2.069613224585228 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.0 | 127.244 | 1.0 | 2.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.0 | 141.9106 | 1.0 | 2.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.3748134531551932 | 920010.2 | 1.3063239951035324 | 2.681137448258726 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.0 | 2004.3333 | 1.0 | 2.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.0 | 4409.188 | 1.0 | 2.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.0 | 56.05561 | 1.0 | 2.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.0 | 18.84948 | 1.0 | 2.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.0 | 25.89064 | 1.0 | 2.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.0 | 29.54674 | 1.0 | 2.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.3125967609617202 | 501.2352 | 1.5710197528026764 | 2.8836165137643963 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.0 | 16.8192 | 1.0 | 2.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.6614908884402708 | 425.2565 | 1.6952420480345392 | 3.3567329364748097 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.0 | 9.25013 | 1.0 | 2.0 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.0 | 16.87553 | 1.0 | 2.0 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.0 | 1037.403 | 1.0 | 2.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.0 | 187.0208 | 1.0 | 2.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.0 | 40.77077 | 1.0 | 2.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.0 | 43.86385 | 1.0 | 2.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.0 | 41.24 | 1.0 | 2.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.0 | 47.74923 | 1.0 | 2.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.0 | 41.58071 | 1.0 | 2.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 0.0 | 8703.026 | 1.960010460729406 | 1.960010460729406 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.0 | 41.04231 | 1.0 | 2.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 0.0 | 2952.14 | 1.7945795253612633 | 1.7945795253612633 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 1.0 | 2.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 1.0 | 2.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.5509856412752494 | 4109.0 | 1.7697736675590168 | 3.3207593088342664 |
| 总分 |  | 35.89988674383243 |  | 40.16656267417566 | 76.0664494180081 |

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
| adjtimex01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| adjtimex03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| alarm02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| alarm03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| alarm06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| asapi_02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| asapi_03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| bind01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| bind02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| bind03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capget01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| capget02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| capset01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capset03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chdir04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| chmod01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| chmod03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| chown01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chown05 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| chroot02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| chroot03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| clock_adjtime01 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| clock_adjtime02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| clock_getres01 | 44 | 44 | 44 | 22 | 23 | 22 | 66 |
| clock_gettime01 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| clock_gettime02 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
| clock_gettime04 | 0 | 6 | 0 | 2 | 6 | 2 | 2 |
| clock_nanosleep02 | 1 | 7 | 1 | 3 | 7 | 3 | 4 |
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
| cp_tests.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| creat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| creat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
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
| dup3_02 | 3 | 4 | 3 | 3 | 3 | 3 | 6 |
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
| epoll_wait03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| epoll_wait04 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| epoll_wait05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_wait07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| eventfd2_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| execl01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execle01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execlp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execv01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execvp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| exit02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit_group01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| faccessat01 | 3 | 3 | 3 | 3 | 4 | 3 | 6 |
| faccessat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| faccessat201 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| faccessat202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fallocate05 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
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
| fcntl08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl09_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl12_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl17_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl29 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fcntl36 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fcntl36_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fdatasync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fdatasync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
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
| fs_bind01.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind03.sh | 37 | 37 | 37 | - | - | - | 37 |
| fs_bind04.sh | 30 | 30 | 30 | - | - | - | 30 |
| fs_bind05.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind06.sh | 29 | 29 | 29 | 0 | 0 | 0 | 29 |
| fs_bind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind07.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind08.sh | 29 | 29 | 29 | 0 | 0 | 0 | 29 |
| fs_bind09.sh | - | - | - | 0 | 0 | 0 | 0 |
| fs_bind10.sh | 34 | 34 | 34 | 0 | 0 | 0 | 34 |
| fs_bind11.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind12.sh | 34 | 34 | 34 | 0 | 0 | 0 | 34 |
| fs_bind13.sh | 24 | 24 | 24 | 0 | 0 | 0 | 24 |
| fs_bind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind16.sh | 19 | 19 | 19 | 0 | 0 | 0 | 19 |
| fs_bind17.sh | 31 | 31 | 31 | 0 | 0 | 0 | 31 |
| fs_bind18.sh | 31 | 31 | 31 | 0 | 0 | 0 | 31 |
| fs_bind20.sh | 31 | 31 | 31 | 0 | 0 | 0 | 31 |
| fs_bind22.sh | 22 | 22 | 22 | 0 | 0 | 0 | 22 |
| fs_bind24.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move13.sh | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| fs_bind_move17.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_rbind01.sh | 28 | 28 | 28 | 0 | 0 | 0 | 28 |
| fs_bind_rbind02.sh | 28 | 28 | 28 | 0 | 0 | 0 | 28 |
| fs_bind_rbind03.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind05.sh | - | - | - | 0 | 0 | 0 | 0 |
| fs_bind_rbind06.sh | 29 | 29 | 29 | - | - | - | 29 |
| fs_bind_rbind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_rbind10.sh | - | - | - | 0 | 0 | 0 | 0 |
| fs_bind_rbind11.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind12.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind13.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind14.sh | 19 | 19 | 19 | - | - | - | 19 |
| fs_bind_rbind15.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind16.sh | 19 | 19 | 19 | 0 | 0 | 0 | 19 |
| fs_bind_rbind17.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind18.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind19.sh | - | - | - | 0 | 0 | 0 | 0 |
| fs_bind_rbind20.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind25.sh | 32 | 32 | 32 | - | - | - | 32 |
| fs_bind_rbind26.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind27.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fs_bind_rbind28.sh | 30 | 30 | 30 | 0 | 0 | 0 | 30 |
| fs_bind_rbind29.sh | 28 | 28 | 28 | 0 | 0 | 0 | 28 |
| fs_bind_rbind30.sh | 22 | 22 | 22 | 0 | 0 | 0 | 22 |
| fs_bind_rbind31.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind32.sh | 22 | 22 | 22 | - | - | - | 22 |
| fs_bind_rbind37.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind38.sh | 0 | 0 | 0 | - | - | - | 0 |
| fs_bind_rbind39.sh | 11 | 11 | 11 | - | - | - | 11 |
| fstat02 | 6 | 6 | 6 | - | - | - | 6 |
| fstat02_64 | 6 | 6 | 6 | - | - | - | 6 |
| fstat03 | 2 | 2 | 2 | - | - | - | 2 |
| fstat03_64 | 2 | 2 | 2 | - | - | - | 2 |
| fstatat01 | 0 | 0 | 0 | - | - | - | 0 |
| fstatfs01 | 2 | 2 | 2 | - | - | - | 2 |
| fstatfs01_64 | 2 | 2 | 2 | - | - | - | 2 |
| fstatfs02 | 2 | 2 | 2 | - | - | - | 2 |
| fstatfs02_64 | 2 | 2 | 2 | - | - | - | 2 |
| fsx-linux | 1 | 1 | 1 | - | - | - | 1 |
| fsync01 | 10 | 10 | 10 | - | - | - | 10 |
| fsync02 | 1 | 1 | 1 | - | - | - | 1 |
| ftest01 | 0 | 0 | 0 | - | - | - | 0 |
| ftest03 | 0 | 0 | 0 | - | - | - | 0 |
| ftest04 | 0 | 0 | 0 | - | - | - | 0 |
| ftest05 | 0 | 0 | 0 | - | - | - | 0 |
| ftest07 | 0 | 0 | 0 | - | - | - | 0 |
| ftest08 | 0 | 0 | 0 | - | - | - | 0 |
| ftruncate01 | 2 | 2 | 2 | - | - | - | 2 |
| ftruncate01_64 | 2 | 2 | 2 | - | - | - | 2 |
| ftruncate03 | 4 | 4 | 4 | - | - | - | 4 |
| ftruncate03_64 | 4 | 4 | 4 | - | - | - | 4 |
| futex_cmp_requeue02 | 3 | 3 | 3 | - | - | - | 3 |
| futex_wait01 | 4 | 4 | 4 | - | - | - | 4 |
| futex_wait02 | 1 | 1 | 1 | - | - | - | 1 |
| futex_wait03 | 1 | 1 | 1 | - | - | - | 1 |
| futex_wait04 | 1 | 1 | 1 | - | - | - | 1 |
| futex_wait05 | 1 | 7 | 1 | - | - | - | 1 |
| futex_wait_bitset01 | 2 | 2 | 2 | - | - | - | 2 |
| futex_wake01 | 6 | 6 | 6 | - | - | - | 6 |
| futex_wake02 | 11 | 11 | 11 | - | - | - | 11 |
| futex_wake03 | 11 | 11 | 11 | - | - | - | 11 |
| generate_lvm_runfile.sh | 1 | 1 | 1 | - | - | - | 1 |
| getcwd01 | 5 | 5 | 5 | - | - | - | 5 |
| getcwd02 | 3 | 3 | 3 | - | - | - | 3 |
| getcwd03 | 1 | 1 | 1 | - | - | - | 1 |
| getdomainname01 | 1 | 1 | 1 | - | - | - | 1 |
| getegid01 | 1 | 1 | 1 | - | - | - | 1 |
| getegid01_16 | 1 | 1 | 1 | - | - | - | 1 |
| getegid02 | 1 | 1 | 1 | - | - | - | 1 |
| getegid02_16 | 1 | 1 | 1 | - | - | - | 1 |
| geteuid01 | 1 | 1 | 1 | - | - | - | 1 |
| geteuid02 | 2 | 2 | 2 | - | - | - | 2 |
| getgid01 | 1 | 1 | 1 | - | - | - | 1 |
| getgid03 | 1 | 1 | 1 | - | - | - | 1 |
| getgroups01 | 0 | 0 | 0 | - | - | - | 0 |
| getgroups03 | 0 | 0 | 0 | - | - | - | 0 |
| gethostname01 | 1 | 1 | 1 | - | - | - | 1 |
| getitimer01 | 30 | 30 | 30 | - | - | - | 30 |
| getitimer02 | 3 | 3 | 3 | - | - | - | 3 |
| getpagesize01 | 1 | 1 | 1 | - | - | - | 1 |
| getpgid01 | 8 | 8 | 8 | - | - | - | 8 |
| getpgid02 | 2 | 2 | 2 | - | - | - | 2 |
| getpgrp01 | 2 | 2 | 2 | - | - | - | 2 |
| getpid02 | 2 | 2 | 2 | - | - | - | 2 |
| getppid02 | 1 | 1 | 1 | - | - | - | 1 |
| getpriority01 | 3 | 3 | 3 | - | - | - | 3 |
| getpriority02 | 4 | 4 | 4 | - | - | - | 4 |
| getrandom01 | 4 | 4 | 4 | - | - | - | 4 |
| getrandom02 | 4 | 4 | 4 | - | - | - | 4 |
| getrandom03 | 9 | 9 | 9 | - | - | - | 9 |
| getrandom04 | 1 | 1 | 1 | - | - | - | 1 |
| getrandom05 | 2 | 2 | 2 | - | - | - | 2 |
| getresgid01 | 0 | 0 | 0 | - | - | - | 0 |
| getresgid02 | 0 | 0 | 0 | - | - | - | 0 |
| getresgid03 | 0 | 0 | 0 | - | - | - | 0 |
| getresuid01 | 0 | 0 | 0 | - | - | - | 0 |
| getresuid02 | 0 | 0 | 0 | - | - | - | 0 |
| getresuid03 | 0 | 0 | 0 | - | - | - | 0 |
| getrlimit01 | 16 | 16 | 16 | - | - | - | 16 |
| getrlimit02 | 2 | 2 | 2 | - | - | - | 2 |
| getrusage01 | 2 | 2 | 2 | - | - | - | 2 |
| getrusage04 | 0 | 0 | 0 | - | - | - | 0 |
| getsid01 | 1 | 1 | 1 | - | - | - | 1 |
| getsid02 | 1 | 1 | 1 | - | - | - | 1 |
| getsockopt02 | 1 | 1 | 1 | - | - | - | 1 |
| gettid01 | 2 | 2 | 2 | - | - | - | 2 |
| gettid02 | 11 | 11 | 11 | - | - | - | 11 |
| gettimeofday01 | 3 | 3 | 3 | - | - | - | 3 |
| gettimeofday02 | 1 | 1 | 1 | - | - | - | 1 |
| getuid01 | 1 | 1 | 1 | - | - | - | 1 |
| getuid03 | 2 | 2 | 2 | - | - | - | 2 |
| inode01 | 0 | 0 | 0 | - | - | - | 0 |
| inode02 | 0 | 0 | 0 | - | - | - | 0 |
| ioctl05 | 3 | 3 | 3 | - | - | - | 3 |
| ioctl_ns07 | 4 | 4 | 4 | - | - | - | 4 |
| kill03 | 3 | 3 | 3 | - | - | - | 3 |
| kill06 | 1 | 1 | 1 | - | - | - | 1 |
| kill07 | 0 | 0 | 0 | - | - | - | 0 |
| kill08 | 0 | 0 | 0 | - | - | - | 0 |
| kill09 | 0 | 0 | 0 | - | - | - | 0 |
| kill10 | 0 | 0 | 0 | - | - | - | 0 |
| kill12 | 0 | 0 | 0 | - | - | - | 0 |
| lchown01 | 0 | 0 | 0 | - | - | - | 0 |
| leapsec01 | 1 | 1 | 1 | - | - | - | 1 |
| lftest | 1 | 1 | 1 | - | - | - | 1 |
| link02 | 2 | 2 | 2 | - | - | - | 2 |
| link05 | 1 | 1 | 1 | - | - | - | 1 |
| link08 | 4 | 4 | 4 | - | - | - | 4 |
| linktest.sh | 0 | 0 | 0 | - | - | - | 0 |
| listen01 | 0 | 0 | 0 | - | - | - | 0 |
| llseek02 | 2 | 2 | 2 | - | - | - | 2 |
| llseek03 | 18 | 18 | 18 | - | - | - | 18 |
| ln_tests.sh | 12 | 12 | 12 | - | - | - | 12 |
| lseek01 | 4 | 4 | 4 | - | - | - | 4 |
| lseek07 | 2 | 2 | 2 | - | - | - | 2 |
| lstat01 | 1 | 1 | 1 | - | - | - | 1 |
| lstat01_64 | 1 | 1 | 1 | - | - | - | 1 |
| madvise01 | 20 | 20 | 20 | - | - | - | 20 |
| madvise05 | 1 | 1 | 1 | - | - | - | 1 |
| mem02 | 0 | 0 | 0 | - | - | - | 0 |
| memcmp01 | 2 | 2 | 2 | - | - | - | 2 |
| memcpy01 | 2 | 2 | 2 | - | - | - | 2 |
| memset01 | 1 | 1 | 1 | - | - | - | 1 |
| mesgq_nstest | 1 | 1 | 1 | - | - | - | 1 |
| mincore01 | 0 | 0 | 0 | - | - | - | 0 |
| mkdir02 | 1 | 1 | 1 | - | - | - | 1 |
| mkdir04 | 1 | 1 | 1 | - | - | - | 1 |
| mkdir05 | 1 | 1 | 1 | - | - | - | 1 |
| mkdir09 | 6 | 6 | 6 | - | - | - | 6 |
| mkdir_tests.sh | 5 | 5 | 5 | - | - | - | 5 |
| mkdirat01 | 0 | 0 | 0 | - | - | - | 0 |
| mkdirat02 | 4 | 4 | 4 | - | - | - | 4 |
| mlock01 | 4 | 4 | 4 | - | - | - | 4 |
| mlock03 | 1 | 1 | 1 | - | - | - | 1 |
| mmap01 | 0 | 0 | 0 | - | - | - | 0 |
| mmap02 | 1 | 1 | 1 | - | - | - | 1 |
| mmap05 | 1 | 1 | 1 | - | - | - | 1 |
| mmap09 | 3 | 3 | 3 | - | - | - | 3 |
| mmap11 | 0 | 0 | 0 | - | - | - | 0 |
| mmap15 | 1 | 1 | 1 | - | - | - | 1 |
| mmap17 | 1 | 1 | 1 | - | - | - | 1 |
| mmap19 | 1 | 1 | 1 | - | - | - | 1 |
| mmap20 | 1 | 1 | 1 | - | - | - | 1 |
| mmapstress01 | 1 | 1 | 1 | - | - | - | 1 |
| mmapstress04 | 1 | 1 | 1 | - | - | - | 1 |
| mount01 | 2 | 2 | 2 | - | - | - | 2 |
| mount05 | 2 | 2 | 2 | - | - | - | 2 |
| mprotect03 | 0 | 0 | 0 | - | - | - | 0 |
| mprotect04 | 0 | 0 | 0 | - | - | - | 0 |
| mprotect05 | 1 | 1 | 1 | - | - | - | 1 |
| mremap02 | 0 | 0 | 0 | - | - | - | 0 |
| msgctl02 | 2 | 2 | 2 | - | - | - | 2 |
| msgctl12 | 3 | 3 | 3 | - | - | - | 3 |
| msgget01 | 1 | 1 | 1 | - | - | - | 1 |
| msync01 | 0 | 0 | 0 | - | - | - | 0 |
| msync02 | 0 | 0 | 0 | - | - | - | 0 |
| munmap01 | 0 | 0 | 0 | - | - | - | 0 |
| munmap02 | 0 | 0 | 0 | - | - | - | 0 |
| nanosleep01 | 1 | 7 | 1 | - | - | - | 1 |
| nanosleep02 | 2 | 2 | 2 | - | - | - | 2 |
| nanosleep04 | 3 | 3 | 3 | - | - | - | 3 |
| newuname01 | 0 | 0 | 0 | - | - | - | 0 |
| nextafter01 | 0 | 0 | 0 | - | - | - | 0 |
| nptl01 | 0 | 0 | 0 | - | - | - | 0 |
| open01 | 2 | 2 | 2 | - | - | - | 2 |
| open03 | 1 | 1 | 1 | - | - | - | 1 |
| open07 | 5 | 5 | 5 | - | - | - | 5 |
| open09 | 2 | 2 | 2 | - | - | - | 2 |
| open10 | 9 | 9 | 9 | - | - | - | 9 |
| open12 | 0 | 0 | 0 | - | - | - | 0 |
| openat02 | 0 | 0 | 0 | - | - | - | 0 |
| openat201 | 16 | 16 | 16 | - | - | - | 16 |
| openat203 | 9 | 9 | 9 | - | - | - | 9 |
| page01 | 0 | 0 | 0 | - | - | - | 0 |
| page02 | 0 | 0 | 0 | - | - | - | 0 |
| pathconf01 | 17 | 17 | 17 | - | - | - | 17 |
| pidfd_open01 | 1 | 1 | 1 | - | - | - | 1 |
| pidfd_open02 | 3 | 3 | 3 | - | - | - | 3 |
| pidfd_open03 | 1 | 1 | 1 | - | - | - | 1 |
| pipe02 | 1 | 1 | 1 | - | - | - | 1 |
| pipe03 | 2 | 2 | 2 | - | - | - | 2 |
| pipe04 | 0 | 0 | 0 | - | - | - | 0 |
| pipe05 | 0 | 0 | 0 | - | - | - | 0 |
| pipe06 | 1 | 1 | 1 | - | - | - | 1 |
| pipe07 | 2 | 2 | 2 | - | - | - | 2 |
| pipe08 | 1 | 1 | 1 | - | - | - | 1 |
| pipe09 | 0 | 0 | 0 | - | - | - | 0 |
| pipe10 | 1 | 1 | 1 | - | - | - | 1 |
| pipe11 | 70 | 70 | 70 | - | - | - | 70 |
| pipe12 | 6 | 6 | 6 | - | - | - | 6 |
| pipe14 | 1 | 1 | 1 | - | - | - | 1 |
| pipe2_01 | 7 | 7 | 7 | - | - | - | 7 |
| pipe2_04 | 2 | 2 | 2 | - | - | - | 2 |
| poll01 | 2 | 2 | 2 | - | - | - | 2 |
| prctl05 | 8 | 8 | 8 | - | - | - | 8 |
| pread01 | 1 | 1 | 1 | - | - | - | 1 |
| pread01_64 | 1 | 1 | 1 | - | - | - | 1 |
| preadv01 | 3 | 3 | 3 | - | - | - | 3 |
| preadv01_64 | 3 | 3 | 3 | - | - | - | 3 |
| pselect01 | 1 | 7 | 1 | - | - | - | 1 |
| pselect01_64 | 0 | 7 | 0 | - | - | - | 0 |
| pselect02 | 3 | 3 | 3 | - | - | - | 3 |
| pselect02_64 | 3 | 3 | 3 | - | - | - | 3 |
| pselect03 | 1 | 1 | 1 | - | - | - | 1 |
| pselect03_64 | 1 | 1 | 1 | - | - | - | 1 |
| pth_str02 | 0 | 0 | 0 | - | - | - | 0 |
| pwrite01 | 1 | 1 | 1 | - | - | - | 1 |
| pwrite01_64 | 1 | 1 | 1 | - | - | - | 1 |
| pwrite03 | 1 | 1 | 1 | - | - | - | 1 |
| pwrite03_64 | 1 | 1 | 1 | - | - | - | 1 |
| pwritev01 | 3 | 3 | 3 | - | - | - | 3 |
| pwritev01_64 | 3 | 3 | 3 | - | - | - | 3 |
| read01 | 1 | 1 | 1 | - | - | - | 1 |
| read04 | 1 | 1 | 1 | - | - | - | 1 |
| readdir01 | 1 | 1 | 1 | - | - | - | 1 |
| readlink01 | 2 | 2 | 2 | - | - | - | 2 |
| readv01 | 10 | 10 | 10 | - | - | - | 10 |
| rename01 | 8 | 8 | 8 | - | - | - | 8 |
| rename03 | 8 | 8 | 8 | - | - | - | 8 |
| rename04 | 1 | 1 | 1 | - | - | - | 1 |
| rename05 | 1 | 1 | 1 | - | - | - | 1 |
| rename06 | 1 | 1 | 1 | - | - | - | 1 |
| rename08 | 2 | 2 | 2 | - | - | - | 2 |
| rename10 | 2 | 2 | 2 | - | - | - | 2 |
| rename13 | 3 | 3 | 3 | - | - | - | 3 |
| rename14 | 0 | 0 | 0 | - | - | - | 0 |
| rmdir01 | 1 | 1 | 1 | - | - | - | 1 |
| rt_sigaction01 | 0 | 0 | 0 | - | - | - | 0 |
| rt_sigaction02 | 0 | 0 | 0 | - | - | - | 0 |
| rt_sigaction03 | 0 | 0 | 0 | - | - | - | 0 |
| rt_sigprocmask01 | 0 | 0 | 0 | - | - | - | 0 |
| rt_sigprocmask02 | 0 | 0 | 0 | - | - | - | 0 |
| rt_sigsuspend01 | 2 | 2 | 2 | - | - | - | 2 |
| sbrk02 | 1 | 1 | 1 | - | - | - | 1 |
| sched_yield01 | 0 | 0 | 0 | - | - | - | 0 |
| sendfile02 | 2 | 2 | 2 | - | - | - | 2 |
| sendfile02_64 | 2 | 2 | 2 | - | - | - | 2 |
| sendfile04 | 5 | 5 | 5 | - | - | - | 5 |
| sendfile04_64 | 5 | 5 | 5 | - | - | - | 5 |
| sendfile05 | 1 | 1 | 1 | - | - | - | 1 |
| sendfile05_64 | 1 | 1 | 1 | - | - | - | 1 |
| sendfile06 | 1 | 1 | 1 | - | - | - | 1 |
| sendfile06_64 | 1 | 1 | 1 | - | - | - | 1 |
| sendfile08 | 1 | 1 | 1 | - | - | - | 1 |
| sendfile08_64 | 1 | 1 | 1 | - | - | - | 1 |
| set_tid_address01 | 0 | 0 | 0 | - | - | - | 0 |
| setegid01 | 4 | 4 | 4 | - | - | - | 4 |
| setegid02 | 1 | 1 | 1 | - | - | - | 1 |
| setgid01 | 1 | 1 | 1 | - | - | - | 1 |
| setgid02 | 1 | 1 | 1 | - | - | - | 1 |
| setgid03 | 2 | 2 | 2 | - | - | - | 2 |
| setgroups01 | 1 | 1 | 1 | - | - | - | 1 |
| setgroups02 | 3 | 3 | 3 | - | - | - | 3 |
| setitimer01 | 18 | 18 | 18 | - | - | - | 18 |
| setitimer02 | 3 | 3 | 3 | - | - | - | 3 |
| setpgid02 | 3 | 3 | 3 | - | - | - | 3 |
| setpgid03 | 3 | 3 | 3 | - | - | - | 3 |
| setpgrp01 | 0 | 0 | 0 | - | - | - | 0 |
| setpgrp02 | 2 | 2 | 2 | - | - | - | 2 |
| setregid01 | 5 | 5 | 5 | - | - | - | 5 |
| setregid02 | 12 | 12 | 12 | - | - | - | 12 |
| setregid03 | 22 | 22 | 22 | - | - | - | 22 |
| setregid04 | 9 | 9 | 9 | - | - | - | 9 |
| setresgid01 | 0 | 0 | 0 | - | - | - | 0 |
| setresgid02 | 6 | 6 | 6 | - | - | - | 6 |
| setresgid03 | 4 | 4 | 4 | - | - | - | 4 |
| setresgid04 | 0 | 0 | 0 | - | - | - | 0 |
| setresuid01 | 9 | 9 | 9 | - | - | - | 9 |
| setresuid02 | 4 | 4 | 4 | - | - | - | 4 |
| setresuid03 | 3 | 3 | 3 | - | - | - | 3 |
| setresuid04 | 3 | 3 | 3 | - | - | - | 3 |
| setresuid05 | 2 | 2 | 2 | - | - | - | 2 |
| setreuid01 | 7 | 7 | 7 | - | - | - | 7 |
| setreuid02 | 7 | 7 | 7 | - | - | - | 7 |
| setreuid03 | 14 | 14 | 14 | - | - | - | 14 |
| setreuid04 | 3 | 3 | 3 | - | - | - | 3 |
| setreuid05 | 14 | 14 | 14 | - | - | - | 14 |
| setreuid06 | 3 | 3 | 3 | - | - | - | 3 |
| setreuid07 | 3 | 3 | 3 | - | - | - | 3 |
| setrlimit04 | 1 | 1 | 1 | - | - | - | 1 |
| setrlimit05 | 1 | 1 | 1 | - | - | - | 1 |
| setsid01 | 0 | 0 | 0 | - | - | - | 0 |
| settimeofday01 | 1 | 1 | 1 | - | - | - | 1 |
| settimeofday02 | 3 | 3 | 3 | - | - | - | 3 |
| setuid01 | 1 | 1 | 1 | - | - | - | 1 |
| setuid03 | 1 | 1 | 1 | - | - | - | 1 |
| setuid04 | 2 | 2 | 2 | - | - | - | 2 |
| shmdt02 | 2 | 2 | 2 | - | - | - | 2 |
| shmem_2nstest | 1 | 1 | 1 | - | - | - | 1 |
| shmnstest | 1 | 1 | 1 | - | - | - | 1 |
| shmt02 | 0 | 0 | 0 | - | - | - | 0 |
| shmt07 | 0 | 0 | 0 | - | - | - | 0 |
| shmt10 | 0 | 0 | 0 | - | - | - | 0 |
| sigaction02 | 0 | 0 | 0 | - | - | - | 0 |
| sigaltstack01 | 0 | 0 | 0 | - | - | - | 0 |
| sighold02 | 1 | 1 | 1 | - | - | - | 1 |
| signal02 | 3 | 3 | 3 | - | - | - | 3 |
| signal03 | 30 | 30 | 30 | - | - | - | 30 |
| signal04 | 28 | 28 | 28 | - | - | - | 28 |
| signal05 | 30 | 30 | 30 | - | - | - | 30 |
| signalfd01 | 0 | 0 | 0 | - | - | - | 0 |
| signalfd4_01 | 0 | 0 | 0 | - | - | - | 0 |
| signalfd4_02 | 0 | 0 | 0 | - | - | - | 0 |
| sigprocmask01 | 0 | 0 | 0 | - | - | - | 0 |
| sigsuspend01 | 1 | 1 | 1 | - | - | - | 1 |
| sigwait01 | 3 | 3 | 3 | - | - | - | 3 |
| socket02 | 4 | 4 | 4 | - | - | - | 4 |
| socketpair02 | 4 | 4 | 4 | - | - | - | 4 |
| splice01 | 1 | 1 | 1 | - | - | - | 1 |
| splice02 | 1 | 1 | 1 | - | - | - | 1 |
| splice04 | 1 | 1 | 1 | - | - | - | 1 |
| splice05 | 1 | 1 | 1 | - | - | - | 1 |
| splice08 | 36 | 36 | 36 | - | - | - | 36 |
| splice09 | 2 | 2 | 2 | - | - | - | 2 |
| stat01 | 12 | 12 | 12 | - | - | - | 12 |
| stat01_64 | 12 | 12 | 12 | - | - | - | 12 |
| stat02 | 2 | 2 | 2 | - | - | - | 2 |
| stat02_64 | 2 | 2 | 2 | - | - | - | 2 |
| statfs01 | 1 | 1 | 1 | - | - | - | 1 |
| statfs01_64 | 1 | 1 | 1 | - | - | - | 1 |
| statfs02 | 6 | 6 | 6 | - | - | - | 6 |
| statfs02_64 | 6 | 6 | 6 | - | - | - | 6 |
| statfs03 | 1 | 1 | 1 | - | - | - | 1 |
| statfs03_64 | 1 | 1 | 1 | - | - | - | 1 |
| statvfs01 | 3 | 3 | 3 | - | - | - | 3 |
| statvfs02 | 5 | 5 | 5 | - | - | - | 5 |
| statx02 | 5 | 5 | 5 | - | - | - | 5 |
| statx03 | 7 | 7 | 7 | - | - | - | 7 |
| stream01 | 0 | 0 | 0 | - | - | - | 0 |
| stream03 | 0 | 0 | 0 | - | - | - | 0 |
| stream04 | 0 | 0 | 0 | - | - | - | 0 |
| stream05 | 0 | 0 | 0 | - | - | - | 0 |
| string01 | 0 | 0 | 0 | - | - | - | 0 |
| symlink01 | 0 | 0 | 0 | - | - | - | 0 |
| symlink02 | 1 | 1 | 1 | - | - | - | 1 |
| symlink04 | 2 | 2 | 2 | - | - | - | 2 |
| sysinfo01 | 0 | 0 | 0 | - | - | - | 0 |
| sysinfo02 | 0 | 0 | 0 | - | - | - | 0 |
| tgkill01 | 1 | 1 | 1 | - | - | - | 1 |
| time01 | 2 | 2 | 2 | - | - | - | 2 |
| timer_delete01 | 8 | 8 | 8 | - | - | - | 8 |
| timer_delete02 | 1 | 1 | 1 | - | - | - | 1 |
| timer_getoverrun01 | 2 | 2 | 2 | - | - | - | 2 |
| timer_gettime01 | 3 | 3 | 3 | - | - | - | 3 |
| timer_settime01 | 32 | 32 | 32 | - | - | - | 32 |
| timer_settime02 | 48 | 48 | 48 | - | - | - | 48 |
| timer_settime03 | 1 | 1 | 1 | - | - | - | 1 |
| times01 | 1 | 1 | 1 | - | - | - | 1 |
| tkill01 | 2 | 2 | 2 | - | - | - | 2 |
| truncate02 | 2 | 2 | 2 | - | - | - | 2 |
| truncate02_64 | 2 | 2 | 2 | - | - | - | 2 |
| umask01 | 1 | 1 | 1 | - | - | - | 1 |
| uname01 | 2 | 2 | 2 | - | - | - | 2 |
| uname02 | 1 | 1 | 1 | - | - | - | 1 |
| utime01 | 3 | 3 | 3 | - | - | - | 3 |
| utime02 | 3 | 3 | 3 | - | - | - | 3 |
| utime03 | 1 | 1 | 1 | - | - | - | 1 |
| utime04 | 3 | 3 | 3 | - | - | - | 3 |
| utime05 | 3 | 3 | 3 | - | - | - | 3 |
| utime07 | 5 | 5 | 5 | - | - | - | 5 |
| utsname01 | 1 | 1 | 1 | - | - | - | 1 |
| vfork01 | 0 | 0 | 0 | - | - | - | 0 |
| vfork02 | 0 | 0 | 0 | - | - | - | 0 |
| wait01 | 1 | 1 | 1 | - | - | - | 1 |
| wait02 | 1 | 1 | 1 | - | - | - | 1 |
| wait401 | 3 | 3 | 3 | - | - | - | 3 |
| wait402 | 1 | 1 | 1 | - | - | - | 1 |
| wait403 | 1 | 1 | 1 | - | - | - | 1 |
| waitid01 | 5 | 5 | 5 | - | - | - | 5 |
| waitid02 | 1 | 1 | 1 | - | - | - | 1 |
| waitid03 | 1 | 1 | 1 | - | - | - | 1 |
| waitid04 | 2 | 2 | 2 | - | - | - | 2 |
| waitid05 | 6 | 6 | 6 | - | - | - | 6 |
| waitid06 | 6 | 6 | 6 | - | - | - | 6 |
| waitid07 | 5 | 5 | 5 | - | - | - | 5 |
| waitid08 | 10 | 10 | 10 | - | - | - | 10 |
| waitid09 | 1 | 1 | 1 | - | - | - | 1 |
| waitid10 | 5 | 5 | 5 | - | - | - | 5 |
| waitid11 | 5 | 5 | 5 | - | - | - | 5 |
| waitpid03 | 2 | 2 | 2 | - | - | - | 2 |
| waitpid04 | 4 | 4 | 4 | - | - | - | 4 |
| waitpid06 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid07 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid08 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid09 | 4 | 4 | 4 | - | - | - | 4 |
| waitpid10 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid11 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid12 | 1 | 1 | 1 | - | - | - | 1 |
| waitpid13 | 1 | 1 | 1 | - | - | - | 1 |
| write01 | 1 | 1 | 1 | - | - | - | 1 |
| write02 | 2 | 2 | 2 | - | - | - | 2 |
| write03 | 1 | 1 | 1 | - | - | - | 1 |
| write05 | 3 | 3 | 3 | - | - | - | 3 |
| write06 | 2 | 2 | 2 | - | - | - | 2 |
| writev01 | 6 | 6 | 6 | - | - | - | 6 |
| writev02 | 0 | 0 | 0 | - | - | - | 0 |
| writev05 | 0 | 0 | 0 | - | - | - | 0 |
| writev06 | 0 | 0 | 0 | - | - | - | 0 |
| writev07 | 8 | 8 | 8 | - | - | - | 8 |
| 总分 |  |  | 3071 |  |  | 1184 | 4255 |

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
| adjtimex01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| adjtimex03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| alarm02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| alarm03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| alarm06 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| asapi_02 | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| asapi_03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| bind01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| bind02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| bind03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capget01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| capget02 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| capset01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| capset03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| chdir04 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| chmod01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| chmod03 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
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
| clock_gettime04 | 0 | 6 | 0 | 1 | 6 | 1 | 1 |
| clock_nanosleep02 | 1 | 7 | 1 | 1 | 7 | 1 | 2 |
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
| cp_tests.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| crash02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| creat01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| creat03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| creat04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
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
| epoll_wait03 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| epoll_wait04 | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| epoll_wait05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| epoll_wait06 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| epoll_wait07 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| eventfd2_01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| eventfd2_03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| execl01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execle01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execlp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execv01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execve06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| execvp01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| exit02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| exit_group01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| faccessat01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| faccessat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| faccessat201 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| faccessat202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fallocate05 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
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
| fcntl08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl09_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl10_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl12 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl12_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| fcntl17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl17_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl22_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl23_64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fcntl29 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| fcntl36 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fcntl36_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| fdatasync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fdatasync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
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
| fs_bind13.sh | 24 | 24 | 24 | 24 | 24 | 24 | 48 |
| fs_bind14.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind16.sh | 19 | 19 | 19 | 19 | 19 | 19 | 38 |
| fs_bind17.sh | 31 | 31 | 31 | 31 | 32 | 31 | 62 |
| fs_bind18.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind20.sh | 31 | 31 | 31 | 31 | 31 | 31 | 62 |
| fs_bind22.sh | 22 | 22 | 22 | 22 | 22 | 22 | 44 |
| fs_bind24.sh | 15 | 15 | 15 | 15 | 15 | 15 | 30 |
| fs_bind_move13.sh | 14 | 14 | 14 | 14 | 14 | 14 | 28 |
| fs_bind_move17.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| fs_bind_rbind01.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind02.sh | 28 | 28 | 28 | 28 | 28 | 28 | 56 |
| fs_bind_rbind03.sh | 37 | 37 | 37 | 37 | 37 | 37 | 74 |
| fs_bind_rbind04.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind05.sh | 38 | 38 | 38 | 38 | 38 | 38 | 76 |
| fs_bind_rbind06.sh | 29 | 29 | 29 | 29 | 29 | 29 | 58 |
| fs_bind_rbind07-2.sh | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| fs_bind_rbind07.sh | 39 | 39 | 39 | 39 | 39 | 39 | 78 |
| fs_bind_rbind08.sh | 29 | 29 | 29 | 29 | 30 | 29 | 58 |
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
| fs_bind_rbind32.sh | 22 | 22 | 22 | 22 | 23 | 22 | 44 |
| fs_bind_rbind37.sh | 34 | 34 | 34 | 34 | 34 | 34 | 68 |
| fs_bind_rbind38.sh | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| fs_bind_rbind39.sh | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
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
| futex_cmp_requeue02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| futex_wait01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| futex_wait02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| futex_wait05 | 1 | 7 | 1 | 1 | 7 | 1 | 2 |
| futex_wait_bitset01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| futex_wake01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| futex_wake02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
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
| gethostname01 | 1 | 2 | 1 | 1 | 1 | 1 | 2 |
| getitimer01 | 30 | 30 | 30 | 30 | 30 | 30 | 60 |
| getitimer02 | 3 | 3 | 3 | 3 | 4 | 3 | 6 |
| getpagesize01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getpgid01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| getpgid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpgrp01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getpid02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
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
| getrusage01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| getrusage04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| getsid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getsockopt02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| gettid01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| gettid02 | 11 | 11 | 11 | 11 | 11 | 11 | 22 |
| gettimeofday01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| gettimeofday02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| getuid03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| inode01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| inode02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ioctl05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| ioctl_ns07 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| kill03 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| kill06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| kill07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kill12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lchown01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| leapsec01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lftest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| link02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| link05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| link08 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| linktest.sh | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| listen01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| llseek02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| llseek03 | 18 | 18 | 18 | 18 | 18 | 18 | 36 |
| ln_tests.sh | 12 | 12 | 12 | 12 | 12 | 12 | 24 |
| lseek01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| lseek07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| lstat01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| lstat01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| madvise01 | 20 | 20 | 20 | 20 | 20 | 20 | 40 |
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
| mlock01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| mlock03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mmap02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mmap05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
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
| mprotect03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mprotect05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| mremap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msgctl02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| msgctl12 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| msgget01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| msync01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| msync02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| munmap01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| munmap02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nanosleep01 | 1 | 7 | 1 | 2 | 7 | 2 | 3 |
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
| openat02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| openat201 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| openat203 | 9 | 9 | 9 | 9 | 9 | 9 | 18 |
| page01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| page02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pathconf01 | 17 | 17 | 17 | 17 | 17 | 17 | 34 |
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
| pipe2_04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| poll01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| prctl05 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| pread01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pread01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| preadv01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| preadv01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect01 | 1 | 7 | 1 | 2 | 7 | 2 | 3 |
| pselect01_64 | 1 | 7 | 1 | 1 | 7 | 1 | 2 |
| pselect02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect02_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pselect03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pselect03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pth_str02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| pwrite01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite01_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwrite03_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| pwritev01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| pwritev01_64 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| read01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| read04 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readdir01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| readlink01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| readv01 | 10 | 10 | 10 | 10 | 10 | 10 | 20 |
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
| sendfile02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| sendfile04 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| sendfile04_64 | 5 | 5 | 5 | 5 | 6 | 5 | 10 |
| sendfile05 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile05_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile06_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| sendfile08_64 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| set_tid_address01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| setegid01 | 4 | 4 | 4 | 4 | 4 | 4 | 8 |
| setegid02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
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
| setresuid01 | 9 | 9 | 9 | 0 | 0 | 0 | 9 |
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
| settimeofday01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| settimeofday02 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| setuid01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| setuid04 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmdt02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| shmem_2nstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmnstest | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| shmt02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| shmt07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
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
| sigwait01 | 3 | 4 | 3 | 3 | 3 | 3 | 6 |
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
| statvfs02 | 4 | 5 | 4 | 5 | 5 | 5 | 9 |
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
| tgkill01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| time01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_delete01 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| timer_delete02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| timer_getoverrun01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| timer_gettime01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| timer_settime01 | 32 | 32 | 32 | 32 | 32 | 32 | 64 |
| timer_settime02 | 48 | 48 | 48 | 48 | 48 | 48 | 96 |
| timer_settime03 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| times01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| tkill01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| truncate02_64 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| umask01 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| uname01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| uname02 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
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
| waitpid04 | 4 | 4 | 4 | 4 | 5 | 4 | 8 |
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
| writev01 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| writev02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| writev07 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| 总分 |  |  | 3901 |  |  | 3899 | 7800 |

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
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.0 | 390.53 | 1.0 | 2.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.0 | 2017.98 | 1.0 | 2.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.0 | 79.75 | 1.0 | 2.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.0 | 2070.62 | 1.0 | 2.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.0 | 27.5 | 1.0 | 2.0 |
| 总分 |  | 5.0 |  | 5.0 | 10.0 |

### netperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.0 | 390.53 | 1.0 | 2.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.0 | 2017.98 | 1.0 | 2.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.0 | 79.75 | 1.0 | 2.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.0 | 2070.62 | 1.0 | 2.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.0 | 27.5 | 1.0 | 2.0 |
| 总分 |  | 5.0 |  | 5.0 | 10.0 |
