# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-19 20:44:18 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-19 23:47:38.894516+08:00 |
| 评测结束 | 2026-12-20 01:53:56.741357+08:00 |
| 源码版本 | `9b17f17ffc6be79faff56662a27fe3744bc4faf7` |
| 内核版本 | 实际加载的 ELF 哈希未核实 |
| LTP 覆盖 | RV、LA 串口均显示竞赛清单请求 671 项。RV 日志未见截断标记，结束于 `ltp-musl` 第 121 项 `fallocate05` 输出期间；LA 日志在 `ltp-musl` 第 448 项 `pselect01_64` 输出期间达到 1 MB 上限被截断。后续结果以平台评分为准。 |
| LTP 明细 | musl：RV 119 项、LA 667 项评分；glibc：RV 无评分行、LA 267 项。`-` 表示平台未列出该架构的结果，不计作零分。 |
| 总分口径 | 总分按平台公布值记录，与分项之和不同。 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 89 | 89 | 92 | 92 | 362 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 4.0 | 4.0 | 0.0 | 4.27765843179377 | 12.277658431793771 |
| iozone | 20.0 | 20.0 | 20.0 | 20.0 | 80.0 |
| iperf | 6.0 | 4.0 | 6.0 | 4.0 | 20.0 |
| libcbench | 30.915144561820284 | 27.0 | 28.969517006828134 | 27.0 | 113.88466156864843 |
| libctest | - | - | 215 | 209 | 424 |
| lmbench | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| ltp | 2858 | 0 | 4254 | 939 | 8051 |
| lua | 9 | 9 | 9 | 9 | 36 |
| netperf | 5.0 | 5.0 | 5.0 | 5.0 | 20.0 |
| 总分 | 3075.9151445618204 | 212.0 | 4683.969517006828 | 1363.2776584317937 | 1937.5633873224665 |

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
| test_pipe | 1 | 4 | 1 | 1 | 4 | 1 | 2 |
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
| 总分 |  |  | 89 |  |  | 89 | 178 |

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
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 1.0 | 2.0 |
| 总分 |  | 4.0 |  | 4.0 | 8.0 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.2776584317937703 | 1862.0 | 0.0 | 1.2776584317937703 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.0 | 1558.125 | 0.0 | 1.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 0.0 | 1.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 0.0 | 1.0 |
| 总分 |  | 4.27765843179377 |  | 0.0 | 4.27765843179377 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 338.78 | 7123.18 | 1.0 | 1103.47 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 84.85 | 3204.25 | 1.0 | 170.16 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 460.12 | 14183.61 | 1.0 | 1435.15 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 61.39 | 3724.0 | 1.0 | 274.73 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 78.75 | 3609.25 | 1.0 | 230.4 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 253.61 | 8305.9 | 1.0 | 1013.06 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 84.59 | 3401.72 | 1.0 | 243.67 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 79.22 | 11082.03 | 1.0 | 117.92 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 72.37 | 7140.81 | 1.0 | 168.18 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 284.98 | 7196.32 | 1.0 | 1082.21 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 64.29 | 3331.39 | 1.0 | 230.23 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 285.68 | 10743.42 | 1.0 | 1217.76 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 181.6 | 4906.05 | 1.0 | 293.98 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 61.94 | 3468.09 | 1.0 | 160.01 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 241.68 | 7004.64 | 1.0 | 521.38 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 228.69 | 11848.11 | 1.0 | 534.02 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 82.63 | 3524.04 | 1.0 | 282.43 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 305.84 | 13064.75 | 1.0 | 1689.37 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 222.71 | 13135.64 | 1.0 | 1093.92 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 130.62 | 7471.07 | 1.0 | 644.25 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 321.13 | 7123.18 | 1.0 | 1354.63 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 66.87 | 3204.25 | 1.0 | 243.89 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 156.84 | 14183.61 | 1.0 | 1678.48 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 48.03 | 3724.0 | 1.0 | 95.04 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 70.48 | 3609.25 | 1.0 | 168.11 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 283.24 | 8305.9 | 1.0 | 650.25 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 79.35 | 3401.72 | 1.0 | 245.91 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 80.61 | 11082.03 | 1.0 | 335.68 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 69.08 | 7140.81 | 1.0 | 141.64 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 150.86 | 7196.32 | 1.0 | 679.81 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 52.9 | 3331.39 | 1.0 | 261.01 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 356.02 | 10743.42 | 1.0 | 802.38 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 91.97 | 4906.05 | 1.0 | 908.85 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 105.77 | 3468.09 | 1.0 | 372.5 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 275.87 | 7004.64 | 1.0 | 984.99 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 371.47 | 11848.11 | 1.0 | 1026.76 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 49.57 | 3524.04 | 1.0 | 268.05 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 364.21 | 13064.75 | 1.0 | 1357.3 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 271.86 | 13135.64 | 1.0 | 1262.59 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 199.29 | 7471.07 | 1.0 | 816.96 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 0.0 | 393.0 | 1.0 | 1.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 1.0 | 2.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 0.0 | 381.0 | 1.0 | 1.0 |
| 总分 |  | 4.0 |  | 6.0 | 10.0 |

### iperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 0.0 | 393.0 | 1.0 | 1.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 0.0 | 442.0 | 1.0 | 1.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 4.0 |  | 6.0 | 10.0 |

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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.955173799539692 | 2.955173799539692 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9835425755370215 | 2.9835425755370215 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0 | 1.006433722 | 1.0 | 2.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.0 | 2.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.0 | 0.083251251 | 1.2431903515780203 | 2.2431903515780203 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.0 | 0.767822967 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.0 | 0.765147171 | 1.116357590244557 | 2.116357590244557 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.1562800915642784 | 2.1562800915642786 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.0 | 0.036977802 | 1.6116521474153602 | 2.6116521474153602 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.0 | 0.109599811 | 1.8489480059413606 | 2.8489480059413603 |
| 总分 |  | 27.0 |  | 30.915144561820284 | 57.91514456182029 |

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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9805715626606508 | 2.980571562660651 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9889454441674852 | 2.988945444167485 |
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
| 总分 |  | 27.0 |  | 28.969517006828134 | 55.969517006828134 |

### libctest-musl

| 测试点 | rv / pass | rv / score | la / pass | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libctest dynamic argv | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic basename | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic clocale_mbfuncs | 0 | 0 | 1 | 1 | 1 |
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
| libctest dynamic fwscanf | 0 | 0 | 1 | 1 | 1 |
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
| libctest dynamic pthread_cond_smasher | 0 | 0 | 1 | 1 | 1 |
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
| libctest dynamic sscanf_long | 0 | 0 | 1 | 1 | 1 |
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
| libctest static clocale_mbfuncs | 0 | 0 | 1 | 1 | 1 |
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
| libctest static sscanf_long | 0 | 0 | 1 | 1 | 1 |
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
| 总分 |  | 209 |  | 215 | 424 |

### lmbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 0.0 | 978.2374643 | 0.0 | 0.0 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 0.0 | 127.244 | 0.0 | 0.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 0.0 | 141.9106 | 0.0 | 0.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 0.0 | 920010.2 | 0.0 | 0.0 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 0.0 | 2004.3333 | 0.0 | 0.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 0.0 | 4409.188 | 0.0 | 0.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 0.0 | 56.05561 | 0.0 | 0.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 0.0 | 18.84948 | 0.0 | 0.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 0.0 | 25.89064 | 0.0 | 0.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 0.0 | 29.54674 | 0.0 | 0.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 0.0 | 501.2352 | 0.0 | 0.0 |
| lmbench Simple read:(microseconds) | 16.8192 | 0.0 | 16.8192 | 0.0 | 0.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 0.0 | 425.2565 | 0.0 | 0.0 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 0.0 | 9.25013 | 0.0 | 0.0 |
| lmbench Simple write:(microseconds) | 16.87553 | 0.0 | 16.87553 | 0.0 | 0.0 |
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
| 总分 |  | 0.0 |  | 0.0 | 0.0 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 0.0 | 978.2374643 | 0.0 | 0.0 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 0.0 | 127.244 | 0.0 | 0.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 0.0 | 141.9106 | 0.0 | 0.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 0.0 | 920010.2 | 0.0 | 0.0 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 0.0 | 2004.3333 | 0.0 | 0.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 0.0 | 4409.188 | 0.0 | 0.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 0.0 | 56.05561 | 0.0 | 0.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 0.0 | 18.84948 | 0.0 | 0.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 0.0 | 25.89064 | 0.0 | 0.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 0.0 | 29.54674 | 0.0 | 0.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 0.0 | 501.2352 | 0.0 | 0.0 |
| lmbench Simple read:(microseconds) | 16.8192 | 0.0 | 16.8192 | 0.0 | 0.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 0.0 | 425.2565 | 0.0 | 0.0 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 0.0 | 9.25013 | 0.0 | 0.0 |
| lmbench Simple write:(microseconds) | 16.87553 | 0.0 | 16.87553 | 0.0 | 0.0 |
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
| 总分 |  | 0.0 |  | 0.0 | 0.0 |

### ltp-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| abort01 | - | - | - | 2 | 2 | 2 | 2 |
| abs01 | - | - | - | 0 | 0 | 0 | 0 |
| accept01 | - | - | - | 5 | 5 | 5 | 5 |
| accept02 | - | - | - | 1 | 1 | 1 | 1 |
| access01 | - | - | - | 199 | 199 | 199 | 199 |
| access02 | - | - | - | 16 | 16 | 16 | 16 |
| access03 | - | - | - | 8 | 8 | 8 | 8 |
| access04 | - | - | - | 12 | 12 | 12 | 12 |
| acct01 | - | - | - | 9 | 9 | 9 | 9 |
| adjtimex01 | - | - | - | 2 | 2 | 2 | 2 |
| adjtimex03 | - | - | - | 1 | 1 | 1 | 1 |
| alarm02 | - | - | - | 6 | 6 | 6 | 6 |
| alarm03 | - | - | - | 2 | 2 | 2 | 2 |
| alarm05 | - | - | - | 3 | 3 | 3 | 3 |
| alarm06 | - | - | - | 2 | 2 | 2 | 2 |
| alarm07 | - | - | - | 2 | 2 | 2 | 2 |
| asapi_02 | - | - | - | 12 | 12 | 12 | 12 |
| asapi_03 | - | - | - | 0 | 0 | 0 | 0 |
| bind01 | - | - | - | 7 | 7 | 7 | 7 |
| bind02 | - | - | - | 1 | 1 | 1 | 1 |
| bind03 | - | - | - | 3 | 3 | 3 | 3 |
| capget01 | - | - | - | 6 | 6 | 6 | 6 |
| capget02 | - | - | - | 5 | 5 | 5 | 5 |
| capset01 | - | - | - | 3 | 3 | 3 | 3 |
| capset03 | - | - | - | 1 | 1 | 1 | 1 |
| chdir04 | - | - | - | 3 | 3 | 3 | 3 |
| chmod01 | - | - | - | 32 | 32 | 32 | 32 |
| chmod03 | - | - | - | 4 | 4 | 4 | 4 |
| chown01 | - | - | - | 1 | 1 | 1 | 1 |
| chown03 | - | - | - | 1 | 1 | 1 | 1 |
| chown05 | - | - | - | 6 | 6 | 6 | 6 |
| chroot02 | - | - | - | 2 | 2 | 2 | 2 |
| chroot03 | - | - | - | 5 | 5 | 5 | 5 |
| clock_adjtime01 | - | - | - | 9 | 9 | 9 | 9 |
| clock_adjtime02 | - | - | - | 6 | 6 | 6 | 6 |
| clock_getres01 | - | - | - | 44 | 44 | 44 | 44 |
| clock_gettime01 | - | - | - | 16 | 16 | 16 | 16 |
| clock_gettime02 | - | - | - | 10 | 10 | 10 | 10 |
| clock_gettime04 | - | - | - | 5 | 6 | 5 | 5 |
| clock_nanosleep02 | - | - | - | 4 | 7 | 4 | 4 |
| clock_nanosleep04 | - | - | - | 4 | 4 | 4 | 4 |
| clock_settime01 | - | - | - | 4 | 4 | 4 | 4 |
| clock_settime02 | - | - | - | 12 | 12 | 12 | 12 |
| clock_settime03 | - | - | - | 1 | 1 | 1 | 1 |
| clone01 | - | - | - | 2 | 2 | 2 | 2 |
| clone02 | - | - | - | 0 | 0 | 0 | 0 |
| clone03 | - | - | - | 1 | 1 | 1 | 1 |
| clone06 | - | - | - | 1 | 1 | 1 | 1 |
| clone07 | - | - | - | 1 | 1 | 1 | 1 |
| clone302 | - | - | - | 12 | 12 | 12 | 12 |
| close01 | - | - | - | 3 | 3 | 3 | 3 |
| close02 | - | - | - | 1 | 1 | 1 | 1 |
| close_range01 | - | - | - | 4 | 4 | 4 | 4 |
| close_range02 | - | - | - | 11 | 11 | 11 | 11 |
| confstr01 | - | - | - | 34 | 34 | 34 | 34 |
| connect01 | - | - | - | 0 | 0 | 0 | 0 |
| copy_file_range01 | - | - | - | 4 | 4 | 4 | 4 |
| cp_tests.sh | - | - | - | 0 | 0 | 0 | 0 |
| crash01 | - | - | - | 0 | 0 | 0 | 0 |
| crash02 | - | - | - | 0 | 0 | 0 | 0 |
| creat01 | - | - | - | 6 | 6 | 6 | 6 |
| creat03 | - | - | - | 1 | 1 | 1 | 1 |
| creat04 | - | - | - | 2 | 2 | 2 | 2 |
| creat06 | - | - | - | 8 | 8 | 8 | 8 |
| creat08 | - | - | - | 9 | 9 | 9 | 9 |
| diotest1 | - | - | - | 0 | 0 | 0 | 0 |
| diotest2 | - | - | - | 0 | 0 | 0 | 0 |
| diotest3 | - | - | - | 0 | 0 | 0 | 0 |
| diotest5 | - | - | - | 0 | 0 | 0 | 0 |
| diotest6 | - | - | - | 0 | 0 | 0 | 0 |
| dirtypipe | - | - | - | 1 | 1 | 1 | 1 |
| dup01 | - | - | - | 2 | 2 | 2 | 2 |
| dup02 | - | - | - | 2 | 2 | 2 | 2 |
| dup03 | - | - | - | 1 | 1 | 1 | 1 |
| dup04 | - | - | - | 2 | 2 | 2 | 2 |
| dup06 | - | - | - | 1 | 1 | 1 | 1 |
| dup07 | - | - | - | 3 | 3 | 3 | 3 |
| dup201 | - | - | - | 4 | 4 | 4 | 4 |
| dup202 | - | - | - | 6 | 6 | 6 | 6 |
| dup203 | - | - | - | 4 | 4 | 4 | 4 |
| dup204 | - | - | - | 4 | 4 | 4 | 4 |
| dup205 | - | - | - | 1 | 1 | 1 | 1 |
| dup206 | - | - | - | 1 | 1 | 1 | 1 |
| dup207 | - | - | - | 2 | 2 | 2 | 2 |
| dup3_01 | - | - | - | 2 | 2 | 2 | 2 |
| dup3_02 | - | - | - | 3 | 3 | 3 | 3 |
| epoll_create1_01 | - | - | - | 2 | 2 | 2 | 2 |
| epoll_create1_02 | - | - | - | 2 | 2 | 2 | 2 |
| epoll_ctl01 | - | - | - | 3 | 3 | 3 | 3 |
| epoll_ctl02 | - | - | - | 9 | 9 | 9 | 9 |
| epoll_ctl03 | - | - | - | 256 | 256 | 256 | 256 |
| epoll_ctl04 | - | - | - | 1 | 1 | 1 | 1 |
| epoll_ctl05 | - | - | - | 1 | 1 | 1 | 1 |
| epoll_pwait01 | - | - | - | 4 | 4 | 4 | 4 |
| epoll_pwait02 | - | - | - | 2 | 2 | 2 | 2 |
| epoll_pwait04 | - | - | - | 2 | 2 | 2 | 2 |
| epoll_pwait05 | - | - | - | 3 | 3 | 3 | 3 |
| epoll_wait03 | - | - | - | 5 | 5 | 5 | 5 |
| epoll_wait04 | - | - | - | 1 | 1 | 1 | 1 |
| epoll_wait05 | - | - | - | 1 | 1 | 1 | 1 |
| epoll_wait06 | - | - | - | 9 | 9 | 9 | 9 |
| epoll_wait07 | - | - | - | 5 | 5 | 5 | 5 |
| eventfd2_01 | - | - | - | 2 | 2 | 2 | 2 |
| eventfd2_02 | - | - | - | 2 | 2 | 2 | 2 |
| eventfd2_03 | - | - | - | 2 | 2 | 2 | 2 |
| execl01 | - | - | - | 1 | 1 | 1 | 1 |
| execle01 | - | - | - | 1 | 1 | 1 | 1 |
| execlp01 | - | - | - | 1 | 1 | 1 | 1 |
| execv01 | - | - | - | 1 | 1 | 1 | 1 |
| execve01 | - | - | - | 1 | 1 | 1 | 1 |
| execve06 | - | - | - | 1 | 1 | 1 | 1 |
| execvp01 | - | - | - | 1 | 1 | 1 | 1 |
| exit01 | - | - | - | 0 | 0 | 0 | 0 |
| exit02 | - | - | - | 1 | 1 | 1 | 1 |
| exit_group01 | - | - | - | 1 | 1 | 1 | 1 |
| faccessat01 | - | - | - | 3 | 3 | 3 | 3 |
| faccessat02 | - | - | - | 2 | 2 | 2 | 2 |
| faccessat201 | - | - | - | 7 | 7 | 7 | 7 |
| faccessat202 | - | - | - | 6 | 6 | 6 | 6 |
| fallocate05 | - | - | - | 4 | 4 | 4 | 4 |
| fchdir01 | - | - | - | 1 | 1 | 1 | 1 |
| fchmod01 | - | - | - | 8 | 8 | 8 | 8 |
| fchmod03 | - | - | - | 1 | 1 | 1 | 1 |
| fchmod04 | - | - | - | 1 | 1 | 1 | 1 |
| fchmodat01 | - | - | - | 6 | 6 | 6 | 6 |
| fchown01 | - | - | - | 1 | 1 | 1 | 1 |
| fchown03 | - | - | - | 1 | 1 | 1 | 1 |
| fchown05 | - | - | - | 6 | 6 | 6 | 6 |
| fchownat01 | - | - | - | 0 | 0 | 0 | 0 |
| fchownat02 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl02 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl02_64 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl03 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl03_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl04 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl04_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl05 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl05_64 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl08 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl08_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl09 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl09_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl10 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl10_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl12 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl12_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl13 | - | - | - | 4 | 4 | 4 | 4 |
| fcntl13_64 | - | - | - | 4 | 4 | 4 | 4 |
| fcntl14 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl14_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl15 | - | - | - | 12 | 12 | 12 | 12 |
| fcntl15_64 | - | - | - | 12 | 12 | 12 | 12 |
| fcntl17 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl17_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl18 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl18_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl22 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl22_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl23 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl23_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl27 | - | - | - | 2 | 2 | 2 | 2 |
| fcntl27_64 | - | - | - | 2 | 2 | 2 | 2 |
| fcntl29 | - | - | - | 3 | 3 | 3 | 3 |
| fcntl31 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl31_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl34 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl34_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl36 | - | - | - | 7 | 7 | 7 | 7 |
| fcntl36_64 | - | - | - | 7 | 7 | 7 | 7 |
| fdatasync01 | - | - | - | 0 | 0 | 0 | 0 |
| fdatasync02 | - | - | - | 0 | 0 | 0 | 0 |
| flock01 | - | - | - | 3 | 3 | 3 | 3 |
| flock02 | - | - | - | 3 | 3 | 3 | 3 |
| flock03 | - | - | - | 3 | 3 | 3 | 3 |
| flock04 | - | - | - | 6 | 6 | 6 | 6 |
| flock06 | - | - | - | 4 | 4 | 4 | 4 |
| fork01 | - | - | - | 2 | 2 | 2 | 2 |
| fork03 | - | - | - | 1 | 1 | 1 | 1 |
| fork04 | - | - | - | 3 | 3 | 3 | 3 |
| fork07 | - | - | - | 1 | 1 | 1 | 1 |
| fork08 | - | - | - | 1 | 1 | 1 | 1 |
| fork09 | - | - | - | 0 | 0 | 0 | 0 |
| fork10 | - | - | - | 2 | 2 | 2 | 2 |
| fork_procs | - | - | - | 1 | 1 | 1 | 1 |
| fpathconf01 | - | - | - | 9 | 9 | 9 | 9 |
| fs_bind01.sh | - | - | - | 29 | 30 | 29 | 29 |
| fs_bind02.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind03.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind04.sh | - | - | - | 30 | 30 | 30 | 30 |
| fs_bind05.sh | - | - | - | 38 | 38 | 38 | 38 |
| fs_bind06.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind07-2.sh | - | - | - | 18 | 18 | 18 | 18 |
| fs_bind07.sh | - | - | - | 39 | 39 | 39 | 39 |
| fs_bind08.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind09.sh | - | - | - | 40 | 40 | 40 | 40 |
| fs_bind10.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind11.sh | - | - | - | 44 | 44 | 44 | 44 |
| fs_bind12.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind13.sh | - | - | - | 24 | 24 | 24 | 24 |
| fs_bind14.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind15.sh | - | - | - | 27 | 27 | 27 | 27 |
| fs_bind16.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind17.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind18.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind19.sh | - | - | - | 36 | 36 | 36 | 36 |
| fs_bind20.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind21.sh | - | - | - | 33 | 33 | 33 | 33 |
| fs_bind22.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind24.sh | - | - | - | 15 | 15 | 15 | 15 |
| fs_bind_move13.sh | - | - | - | 14 | 14 | 14 | 14 |
| fs_bind_move17.sh | - | - | - | 12 | 12 | 12 | 12 |
| fs_bind_rbind01.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind02.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind03.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind04.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind05.sh | - | - | - | 38 | 38 | 38 | 38 |
| fs_bind_rbind06.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind07-2.sh | - | - | - | 18 | 18 | 18 | 18 |
| fs_bind_rbind07.sh | - | - | - | 39 | 39 | 39 | 39 |
| fs_bind_rbind08.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind09.sh | - | - | - | 40 | 40 | 40 | 40 |
| fs_bind_rbind10.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind11.sh | - | - | - | 44 | 44 | 44 | 44 |
| fs_bind_rbind12.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind13.sh | - | - | - | 24 | 24 | 24 | 24 |
| fs_bind_rbind14.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind_rbind15.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind16.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind_rbind17.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind18.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind19.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind20.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind25.sh | - | - | - | 32 | 32 | 32 | 32 |
| fs_bind_rbind26.sh | - | - | - | 0 | 0 | 0 | 0 |
| fs_bind_rbind27.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind28.sh | - | - | - | 30 | 30 | 30 | 30 |
| fs_bind_rbind29.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind30.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind_rbind31.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind32.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind_rbind33.sh | - | - | - | 33 | 33 | 33 | 33 |
| fs_bind_rbind37.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind38.sh | - | - | - | 32 | 32 | 32 | 32 |
| fs_bind_rbind39.sh | - | - | - | 11 | 11 | 11 | 11 |
| fstat02 | - | - | - | 6 | 6 | 6 | 6 |
| fstat02_64 | - | - | - | 6 | 6 | 6 | 6 |
| fstat03 | - | - | - | 2 | 2 | 2 | 2 |
| fstat03_64 | - | - | - | 2 | 2 | 2 | 2 |
| fstatat01 | - | - | - | 0 | 0 | 0 | 0 |
| fstatfs01 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs01_64 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs02 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs02_64 | - | - | - | 2 | 2 | 2 | 2 |
| fsx-linux | - | - | - | 1 | 1 | 1 | 1 |
| fsync01 | - | - | - | 10 | 10 | 10 | 10 |
| fsync02 | - | - | - | 1 | 1 | 1 | 1 |
| ftest01 | - | - | - | 0 | 0 | 0 | 0 |
| ftest03 | - | - | - | 0 | 0 | 0 | 0 |
| ftest04 | - | - | - | 0 | 0 | 0 | 0 |
| ftest05 | - | - | - | 0 | 0 | 0 | 0 |
| ftest07 | - | - | - | 0 | 0 | 0 | 0 |
| ftest08 | - | - | - | 0 | 0 | 0 | 0 |
| ftruncate01 | - | - | - | 2 | 2 | 2 | 2 |
| ftruncate01_64 | - | - | - | 2 | 2 | 2 | 2 |
| ftruncate03 | - | - | - | 4 | 4 | 4 | 4 |
| ftruncate03_64 | - | - | - | 4 | 4 | 4 | 4 |
| futex_cmp_requeue01 | - | - | - | 0 | 0 | 0 | 0 |
| 总分 |  |  | 0 |  |  | 2858 | 2858 |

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
| clock_gettime04 | 0 | 6 | 0 | 2 | 6 | 2 | 2 |
| clock_nanosleep02 | 0 | 2 | 0 | 3 | 7 | 3 | 3 |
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
| copy_file_range01 | 0 | 1 | 0 | 4 | 4 | 4 | 4 |
| cp_tests.sh | 0 | 0 | 0 | 10 | 10 | 10 | 10 |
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
| faccessat01 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| faccessat02 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| faccessat201 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| faccessat202 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| fallocate05 | - | - | - | 4 | 4 | 4 | 4 |
| fchdir01 | - | - | - | 1 | 1 | 1 | 1 |
| fchmod01 | - | - | - | 8 | 8 | 8 | 8 |
| fchmod03 | - | - | - | 1 | 1 | 1 | 1 |
| fchmod04 | - | - | - | 1 | 1 | 1 | 1 |
| fchmodat01 | - | - | - | 6 | 6 | 6 | 6 |
| fchown01 | - | - | - | 1 | 1 | 1 | 1 |
| fchown03 | - | - | - | 1 | 1 | 1 | 1 |
| fchown05 | - | - | - | 6 | 6 | 6 | 6 |
| fchownat01 | - | - | - | 0 | 0 | 0 | 0 |
| fchownat02 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl02 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl02_64 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl03 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl03_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl04 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl04_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl05 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl05_64 | - | - | - | 6 | 6 | 6 | 6 |
| fcntl08 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl08_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl09 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl09_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl10 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl10_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl12 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl12_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl13 | - | - | - | 4 | 4 | 4 | 4 |
| fcntl13_64 | - | - | - | 4 | 4 | 4 | 4 |
| fcntl14 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl14_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl15 | - | - | - | 12 | 12 | 12 | 12 |
| fcntl15_64 | - | - | - | 12 | 12 | 12 | 12 |
| fcntl17 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl17_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl18 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl18_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl22 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl22_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl23 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl23_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl27 | - | - | - | 2 | 2 | 2 | 2 |
| fcntl27_64 | - | - | - | 2 | 2 | 2 | 2 |
| fcntl29 | - | - | - | 3 | 3 | 3 | 3 |
| fcntl31 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl31_64 | - | - | - | 0 | 0 | 0 | 0 |
| fcntl34 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl34_64 | - | - | - | 1 | 1 | 1 | 1 |
| fcntl36 | - | - | - | 7 | 7 | 7 | 7 |
| fcntl36_64 | - | - | - | 7 | 7 | 7 | 7 |
| fdatasync01 | - | - | - | 0 | 0 | 0 | 0 |
| fdatasync02 | - | - | - | 0 | 0 | 0 | 0 |
| flock01 | - | - | - | 3 | 3 | 3 | 3 |
| flock02 | - | - | - | 3 | 3 | 3 | 3 |
| flock03 | - | - | - | 3 | 3 | 3 | 3 |
| flock04 | - | - | - | 6 | 6 | 6 | 6 |
| flock06 | - | - | - | 4 | 4 | 4 | 4 |
| fork01 | - | - | - | 2 | 2 | 2 | 2 |
| fork03 | - | - | - | 1 | 1 | 1 | 1 |
| fork04 | - | - | - | 3 | 3 | 3 | 3 |
| fork07 | - | - | - | 1 | 1 | 1 | 1 |
| fork08 | - | - | - | 1 | 1 | 1 | 1 |
| fork09 | - | - | - | 0 | 0 | 0 | 0 |
| fork10 | - | - | - | 2 | 2 | 2 | 2 |
| fork_procs | - | - | - | 1 | 1 | 1 | 1 |
| fpathconf01 | - | - | - | 9 | 9 | 9 | 9 |
| fs_bind01.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind02.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind03.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind04.sh | - | - | - | 30 | 30 | 30 | 30 |
| fs_bind05.sh | - | - | - | 38 | 38 | 38 | 38 |
| fs_bind06.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind07-2.sh | - | - | - | 18 | 18 | 18 | 18 |
| fs_bind07.sh | - | - | - | 39 | 39 | 39 | 39 |
| fs_bind08.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind09.sh | - | - | - | 40 | 40 | 40 | 40 |
| fs_bind10.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind11.sh | - | - | - | 44 | 44 | 44 | 44 |
| fs_bind12.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind13.sh | - | - | - | 24 | 24 | 24 | 24 |
| fs_bind14.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind15.sh | - | - | - | 27 | 27 | 27 | 27 |
| fs_bind16.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind17.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind18.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind19.sh | - | - | - | 36 | 36 | 36 | 36 |
| fs_bind20.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind21.sh | - | - | - | 33 | 33 | 33 | 33 |
| fs_bind22.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind24.sh | - | - | - | 15 | 15 | 15 | 15 |
| fs_bind_move13.sh | - | - | - | 14 | 14 | 14 | 14 |
| fs_bind_move17.sh | - | - | - | 12 | 12 | 12 | 12 |
| fs_bind_rbind01.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind02.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind03.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind04.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind05.sh | - | - | - | 38 | 38 | 38 | 38 |
| fs_bind_rbind06.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind07-2.sh | - | - | - | 18 | 18 | 18 | 18 |
| fs_bind_rbind07.sh | - | - | - | 39 | 39 | 39 | 39 |
| fs_bind_rbind08.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind09.sh | - | - | - | 40 | 40 | 40 | 40 |
| fs_bind_rbind10.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind11.sh | - | - | - | 44 | 44 | 44 | 44 |
| fs_bind_rbind12.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind13.sh | - | - | - | 24 | 24 | 24 | 24 |
| fs_bind_rbind14.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind_rbind15.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind16.sh | - | - | - | 19 | 19 | 19 | 19 |
| fs_bind_rbind17.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind18.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind19.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind20.sh | - | - | - | 31 | 31 | 31 | 31 |
| fs_bind_rbind25.sh | - | - | - | 32 | 32 | 32 | 32 |
| fs_bind_rbind26.sh | - | - | - | 30 | 30 | 30 | 30 |
| fs_bind_rbind27.sh | - | - | - | 37 | 37 | 37 | 37 |
| fs_bind_rbind28.sh | - | - | - | 30 | 30 | 30 | 30 |
| fs_bind_rbind29.sh | - | - | - | 28 | 28 | 28 | 28 |
| fs_bind_rbind30.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind_rbind31.sh | - | - | - | 29 | 29 | 29 | 29 |
| fs_bind_rbind32.sh | - | - | - | 22 | 22 | 22 | 22 |
| fs_bind_rbind33.sh | - | - | - | 33 | 33 | 33 | 33 |
| fs_bind_rbind37.sh | - | - | - | 34 | 34 | 34 | 34 |
| fs_bind_rbind38.sh | - | - | - | 32 | 32 | 32 | 32 |
| fs_bind_rbind39.sh | - | - | - | 11 | 11 | 11 | 11 |
| fstat02 | - | - | - | 6 | 6 | 6 | 6 |
| fstat02_64 | - | - | - | 6 | 6 | 6 | 6 |
| fstat03 | - | - | - | 2 | 2 | 2 | 2 |
| fstat03_64 | - | - | - | 2 | 2 | 2 | 2 |
| fstatat01 | - | - | - | 0 | 0 | 0 | 0 |
| fstatfs01 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs01_64 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs02 | - | - | - | 2 | 2 | 2 | 2 |
| fstatfs02_64 | - | - | - | 2 | 2 | 2 | 2 |
| fsx-linux | - | - | - | 1 | 1 | 1 | 1 |
| fsync01 | - | - | - | 10 | 10 | 10 | 10 |
| fsync02 | - | - | - | 1 | 1 | 1 | 1 |
| ftest01 | - | - | - | 0 | 0 | 0 | 0 |
| ftest03 | - | - | - | 0 | 0 | 0 | 0 |
| ftest04 | - | - | - | 0 | 0 | 0 | 0 |
| ftest05 | - | - | - | 0 | 0 | 0 | 0 |
| ftest07 | - | - | - | 0 | 0 | 0 | 0 |
| ftest08 | - | - | - | 0 | 0 | 0 | 0 |
| ftruncate01 | - | - | - | 2 | 2 | 2 | 2 |
| ftruncate01_64 | - | - | - | 2 | 2 | 2 | 2 |
| ftruncate03 | - | - | - | 4 | 4 | 4 | 4 |
| ftruncate03_64 | - | - | - | 4 | 4 | 4 | 4 |
| futex_cmp_requeue01 | - | - | - | 0 | 0 | 0 | 0 |
| futex_cmp_requeue02 | - | - | - | 3 | 3 | 3 | 3 |
| futex_wait01 | - | - | - | 4 | 4 | 4 | 4 |
| futex_wait02 | - | - | - | 1 | 1 | 1 | 1 |
| futex_wait03 | - | - | - | 1 | 1 | 1 | 1 |
| futex_wait04 | - | - | - | 1 | 1 | 1 | 1 |
| futex_wait05 | - | - | - | 2 | 7 | 2 | 2 |
| futex_wait_bitset01 | - | - | - | 2 | 2 | 2 | 2 |
| futex_wake01 | - | - | - | 6 | 6 | 6 | 6 |
| futex_wake02 | - | - | - | 11 | 11 | 11 | 11 |
| futex_wake03 | - | - | - | 11 | 11 | 11 | 11 |
| generate_lvm_runfile.sh | - | - | - | 1 | 1 | 1 | 1 |
| getcwd01 | - | - | - | 5 | 5 | 5 | 5 |
| getcwd02 | - | - | - | 3 | 3 | 3 | 3 |
| getcwd03 | - | - | - | 1 | 1 | 1 | 1 |
| getdomainname01 | - | - | - | 1 | 1 | 1 | 1 |
| getegid01 | - | - | - | 1 | 1 | 1 | 1 |
| getegid01_16 | - | - | - | 1 | 1 | 1 | 1 |
| getegid02 | - | - | - | 1 | 1 | 1 | 1 |
| getegid02_16 | - | - | - | 1 | 1 | 1 | 1 |
| geteuid01 | - | - | - | 1 | 1 | 1 | 1 |
| geteuid02 | - | - | - | 2 | 2 | 2 | 2 |
| getgid01 | - | - | - | 1 | 1 | 1 | 1 |
| getgid03 | - | - | - | 1 | 1 | 1 | 1 |
| getgroups01 | - | - | - | 0 | 0 | 0 | 0 |
| getgroups03 | - | - | - | 0 | 0 | 0 | 0 |
| gethostname01 | - | - | - | 1 | 1 | 1 | 1 |
| getitimer01 | - | - | - | 30 | 30 | 30 | 30 |
| getitimer02 | - | - | - | 3 | 3 | 3 | 3 |
| getpagesize01 | - | - | - | 1 | 1 | 1 | 1 |
| getpgid01 | - | - | - | 8 | 8 | 8 | 8 |
| getpgid02 | - | - | - | 2 | 2 | 2 | 2 |
| getpgrp01 | - | - | - | 2 | 2 | 2 | 2 |
| getpid02 | - | - | - | 2 | 2 | 2 | 2 |
| getppid02 | - | - | - | 1 | 1 | 1 | 1 |
| getpriority01 | - | - | - | 3 | 3 | 3 | 3 |
| getpriority02 | - | - | - | 4 | 4 | 4 | 4 |
| getrandom01 | - | - | - | 4 | 4 | 4 | 4 |
| getrandom02 | - | - | - | 4 | 4 | 4 | 4 |
| getrandom03 | - | - | - | 9 | 9 | 9 | 9 |
| getrandom04 | - | - | - | 1 | 1 | 1 | 1 |
| getrandom05 | - | - | - | 2 | 2 | 2 | 2 |
| getresgid01 | - | - | - | 0 | 0 | 0 | 0 |
| getresgid02 | - | - | - | 0 | 0 | 0 | 0 |
| getresgid03 | - | - | - | 0 | 0 | 0 | 0 |
| getresuid01 | - | - | - | 0 | 0 | 0 | 0 |
| getresuid02 | - | - | - | 0 | 0 | 0 | 0 |
| getresuid03 | - | - | - | 0 | 0 | 0 | 0 |
| getrlimit01 | - | - | - | 16 | 16 | 16 | 16 |
| getrlimit02 | - | - | - | 2 | 2 | 2 | 2 |
| getrusage01 | - | - | - | 2 | 2 | 2 | 2 |
| getrusage04 | - | - | - | 0 | 0 | 0 | 0 |
| getsid01 | - | - | - | 1 | 1 | 1 | 1 |
| getsid02 | - | - | - | 1 | 1 | 1 | 1 |
| getsockopt02 | - | - | - | 1 | 1 | 1 | 1 |
| gettid01 | - | - | - | 2 | 2 | 2 | 2 |
| gettid02 | - | - | - | 11 | 11 | 11 | 11 |
| gettimeofday01 | - | - | - | 3 | 3 | 3 | 3 |
| gettimeofday02 | - | - | - | 1 | 1 | 1 | 1 |
| getuid01 | - | - | - | 1 | 1 | 1 | 1 |
| getuid03 | - | - | - | 2 | 2 | 2 | 2 |
| inode01 | - | - | - | 0 | 0 | 0 | 0 |
| inode02 | - | - | - | 0 | 0 | 0 | 0 |
| ioctl05 | - | - | - | 3 | 3 | 3 | 3 |
| ioctl_ns07 | - | - | - | 4 | 4 | 4 | 4 |
| kill03 | - | - | - | 3 | 3 | 3 | 3 |
| kill06 | - | - | - | 1 | 1 | 1 | 1 |
| kill07 | - | - | - | 0 | 0 | 0 | 0 |
| kill08 | - | - | - | 0 | 0 | 0 | 0 |
| kill09 | - | - | - | 0 | 0 | 0 | 0 |
| kill10 | - | - | - | 0 | 0 | 0 | 0 |
| kill12 | - | - | - | 0 | 0 | 0 | 0 |
| lchown01 | - | - | - | 0 | 0 | 0 | 0 |
| leapsec01 | - | - | - | 1 | 1 | 1 | 1 |
| lftest | - | - | - | 1 | 1 | 1 | 1 |
| link02 | - | - | - | 2 | 2 | 2 | 2 |
| link05 | - | - | - | 1 | 1 | 1 | 1 |
| link08 | - | - | - | 4 | 4 | 4 | 4 |
| linktest.sh | - | - | - | 0 | 1 | 0 | 0 |
| listen01 | - | - | - | 0 | 0 | 0 | 0 |
| llseek02 | - | - | - | 2 | 2 | 2 | 2 |
| llseek03 | - | - | - | 18 | 18 | 18 | 18 |
| ln_tests.sh | - | - | - | 12 | 12 | 12 | 12 |
| lseek01 | - | - | - | 4 | 4 | 4 | 4 |
| lseek07 | - | - | - | 2 | 2 | 2 | 2 |
| lstat01 | - | - | - | 1 | 1 | 1 | 1 |
| lstat01_64 | - | - | - | 1 | 1 | 1 | 1 |
| madvise01 | - | - | - | 20 | 20 | 20 | 20 |
| madvise05 | - | - | - | 1 | 1 | 1 | 1 |
| mem02 | - | - | - | 0 | 0 | 0 | 0 |
| memcmp01 | - | - | - | 2 | 2 | 2 | 2 |
| memcpy01 | - | - | - | 2 | 2 | 2 | 2 |
| memset01 | - | - | - | 1 | 1 | 1 | 1 |
| mesgq_nstest | - | - | - | 1 | 1 | 1 | 1 |
| mincore01 | - | - | - | 0 | 0 | 0 | 0 |
| mkdir02 | - | - | - | 1 | 1 | 1 | 1 |
| mkdir04 | - | - | - | 1 | 1 | 1 | 1 |
| mkdir05 | - | - | - | 1 | 1 | 1 | 1 |
| mkdir09 | - | - | - | 6 | 6 | 6 | 6 |
| mkdir_tests.sh | - | - | - | 5 | 5 | 5 | 5 |
| mkdirat01 | - | - | - | 0 | 0 | 0 | 0 |
| mkdirat02 | - | - | - | 4 | 4 | 4 | 4 |
| mlock01 | - | - | - | 4 | 4 | 4 | 4 |
| mlock03 | - | - | - | 1 | 1 | 1 | 1 |
| mmap01 | - | - | - | 0 | 0 | 0 | 0 |
| mmap02 | - | - | - | 1 | 1 | 1 | 1 |
| mmap05 | - | - | - | 1 | 1 | 1 | 1 |
| mmap09 | - | - | - | 3 | 3 | 3 | 3 |
| mmap11 | - | - | - | 0 | 0 | 0 | 0 |
| mmap15 | - | - | - | 1 | 1 | 1 | 1 |
| mmap17 | - | - | - | 1 | 1 | 1 | 1 |
| mmap19 | - | - | - | 1 | 1 | 1 | 1 |
| mmap20 | - | - | - | 1 | 1 | 1 | 1 |
| mmapstress01 | - | - | - | 1 | 1 | 1 | 1 |
| mmapstress04 | - | - | - | 1 | 1 | 1 | 1 |
| mount01 | - | - | - | 2 | 2 | 2 | 2 |
| mount05 | - | - | - | 2 | 2 | 2 | 2 |
| mprotect03 | - | - | - | 0 | 0 | 0 | 0 |
| mprotect04 | - | - | - | 0 | 0 | 0 | 0 |
| mprotect05 | - | - | - | 1 | 1 | 1 | 1 |
| mq_notify02 | - | - | - | 2 | 2 | 2 | 2 |
| mremap02 | - | - | - | 0 | 0 | 0 | 0 |
| msgctl01 | - | - | - | 14 | 14 | 14 | 14 |
| msgctl02 | - | - | - | 2 | 2 | 2 | 2 |
| msgctl03 | - | - | - | 2 | 2 | 2 | 2 |
| msgctl12 | - | - | - | 3 | 3 | 3 | 3 |
| msgget01 | - | - | - | 1 | 1 | 1 | 1 |
| msgget02 | - | - | - | 6 | 6 | 6 | 6 |
| msgrcv01 | - | - | - | 4 | 4 | 4 | 4 |
| msgrcv08 | - | - | - | 1 | 1 | 1 | 1 |
| msgsnd01 | - | - | - | 3 | 3 | 3 | 3 |
| msgsnd02 | - | - | - | 6 | 6 | 6 | 6 |
| msync01 | - | - | - | 0 | 0 | 0 | 0 |
| msync02 | - | - | - | 0 | 0 | 0 | 0 |
| munmap01 | - | - | - | 0 | 0 | 0 | 0 |
| munmap02 | - | - | - | 0 | 0 | 0 | 0 |
| nanosleep01 | - | - | - | 4 | 7 | 4 | 4 |
| nanosleep02 | - | - | - | 2 | 2 | 2 | 2 |
| nanosleep04 | - | - | - | 3 | 3 | 3 | 3 |
| newuname01 | - | - | - | 0 | 0 | 0 | 0 |
| nextafter01 | - | - | - | 0 | 0 | 0 | 0 |
| nptl01 | - | - | - | 0 | 0 | 0 | 0 |
| open01 | - | - | - | 2 | 2 | 2 | 2 |
| open03 | - | - | - | 1 | 1 | 1 | 1 |
| open07 | - | - | - | 5 | 5 | 5 | 5 |
| open09 | - | - | - | 2 | 2 | 2 | 2 |
| open10 | - | - | - | 9 | 9 | 9 | 9 |
| open12 | - | - | - | 0 | 0 | 0 | 0 |
| openat02 | - | - | - | 0 | 0 | 0 | 0 |
| openat201 | - | - | - | 16 | 16 | 16 | 16 |
| openat203 | - | - | - | 9 | 9 | 9 | 9 |
| page01 | - | - | - | 0 | 0 | 0 | 0 |
| page02 | - | - | - | 0 | 0 | 0 | 0 |
| pathconf01 | - | - | - | 17 | 17 | 17 | 17 |
| pidfd_open01 | - | - | - | 1 | 1 | 1 | 1 |
| pidfd_open02 | - | - | - | 3 | 3 | 3 | 3 |
| pidfd_open03 | - | - | - | 1 | 1 | 1 | 1 |
| pipe02 | - | - | - | 1 | 1 | 1 | 1 |
| pipe03 | - | - | - | 2 | 2 | 2 | 2 |
| pipe04 | - | - | - | 0 | 0 | 0 | 0 |
| pipe05 | - | - | - | 0 | 0 | 0 | 0 |
| pipe06 | - | - | - | 1 | 1 | 1 | 1 |
| pipe07 | - | - | - | 2 | 2 | 2 | 2 |
| pipe08 | - | - | - | 1 | 1 | 1 | 1 |
| pipe09 | - | - | - | 0 | 0 | 0 | 0 |
| pipe10 | - | - | - | 1 | 1 | 1 | 1 |
| pipe11 | - | - | - | 70 | 70 | 70 | 70 |
| pipe12 | - | - | - | 6 | 6 | 6 | 6 |
| pipe14 | - | - | - | 1 | 1 | 1 | 1 |
| pipe2_01 | - | - | - | 7 | 7 | 7 | 7 |
| pipe2_04 | - | - | - | 2 | 2 | 2 | 2 |
| poll01 | - | - | - | 2 | 2 | 2 | 2 |
| ppoll01 | - | - | - | 20 | 20 | 20 | 20 |
| prctl05 | - | - | - | 8 | 8 | 8 | 8 |
| pread01 | - | - | - | 1 | 1 | 1 | 1 |
| pread01_64 | - | - | - | 1 | 1 | 1 | 1 |
| preadv01 | - | - | - | 3 | 3 | 3 | 3 |
| preadv01_64 | - | - | - | 3 | 3 | 3 | 3 |
| pselect01 | - | - | - | 2 | 7 | 2 | 2 |
| pselect01_64 | - | - | - | 2 | 7 | 2 | 2 |
| pselect02 | - | - | - | 3 | 3 | 3 | 3 |
| pselect02_64 | - | - | - | 3 | 3 | 3 | 3 |
| pselect03 | - | - | - | 1 | 1 | 1 | 1 |
| pselect03_64 | - | - | - | 1 | 1 | 1 | 1 |
| pth_str02 | - | - | - | 0 | 0 | 0 | 0 |
| pwrite01 | - | - | - | 1 | 1 | 1 | 1 |
| pwrite01_64 | - | - | - | 1 | 1 | 1 | 1 |
| pwrite03 | - | - | - | 1 | 1 | 1 | 1 |
| pwrite03_64 | - | - | - | 1 | 1 | 1 | 1 |
| pwritev01 | - | - | - | 3 | 3 | 3 | 3 |
| pwritev01_64 | - | - | - | 3 | 3 | 3 | 3 |
| read01 | - | - | - | 1 | 1 | 1 | 1 |
| read04 | - | - | - | 1 | 1 | 1 | 1 |
| readdir01 | - | - | - | 1 | 1 | 1 | 1 |
| readlink01 | - | - | - | 2 | 2 | 2 | 2 |
| readv01 | - | - | - | 10 | 10 | 10 | 10 |
| rename01 | - | - | - | 8 | 8 | 8 | 8 |
| rename03 | - | - | - | 8 | 8 | 8 | 8 |
| rename04 | - | - | - | 1 | 1 | 1 | 1 |
| rename05 | - | - | - | 1 | 1 | 1 | 1 |
| rename06 | - | - | - | 1 | 1 | 1 | 1 |
| rename08 | - | - | - | 2 | 2 | 2 | 2 |
| rename10 | - | - | - | 2 | 2 | 2 | 2 |
| rename13 | - | - | - | 3 | 3 | 3 | 3 |
| rename14 | - | - | - | 0 | 0 | 0 | 0 |
| rmdir01 | - | - | - | 1 | 1 | 1 | 1 |
| rt_sigaction01 | - | - | - | 0 | 0 | 0 | 0 |
| rt_sigaction02 | - | - | - | 0 | 0 | 0 | 0 |
| rt_sigaction03 | - | - | - | 0 | 0 | 0 | 0 |
| rt_sigprocmask01 | - | - | - | 0 | 0 | 0 | 0 |
| rt_sigprocmask02 | - | - | - | 0 | 0 | 0 | 0 |
| rt_sigsuspend01 | - | - | - | 2 | 2 | 2 | 2 |
| sbrk02 | - | - | - | 1 | 1 | 1 | 1 |
| sched_yield01 | - | - | - | 0 | 0 | 0 | 0 |
| semctl01 | - | - | - | 13 | 13 | 13 | 13 |
| semctl02 | - | - | - | 1 | 1 | 1 | 1 |
| semctl04 | - | - | - | 2 | 2 | 2 | 2 |
| semctl05 | - | - | - | 3 | 3 | 3 | 3 |
| semctl06 | - | - | - | 0 | 0 | 0 | 0 |
| semctl07 | - | - | - | 16 | 16 | 16 | 16 |
| semctl09 | - | - | - | 16 | 16 | 16 | 16 |
| semget01 | - | - | - | 3 | 3 | 3 | 3 |
| semget02 | - | - | - | 6 | 6 | 6 | 6 |
| semop01 | - | - | - | 4 | 4 | 4 | 4 |
| semop03 | - | - | - | 8 | 8 | 8 | 8 |
| semop04 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile02 | - | - | - | 2 | 2 | 2 | 2 |
| sendfile02_64 | - | - | - | 2 | 2 | 2 | 2 |
| sendfile04 | - | - | - | 5 | 5 | 5 | 5 |
| sendfile04_64 | - | - | - | 5 | 5 | 5 | 5 |
| sendfile05 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile05_64 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile06 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile06_64 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile08 | - | - | - | 1 | 1 | 1 | 1 |
| sendfile08_64 | - | - | - | 1 | 1 | 1 | 1 |
| set_tid_address01 | - | - | - | 0 | 0 | 0 | 0 |
| setegid01 | - | - | - | 4 | 4 | 4 | 4 |
| setegid02 | - | - | - | 1 | 1 | 1 | 1 |
| setgid01 | - | - | - | 1 | 1 | 1 | 1 |
| setgid02 | - | - | - | 1 | 1 | 1 | 1 |
| setgid03 | - | - | - | 2 | 2 | 2 | 2 |
| setgroups01 | - | - | - | 1 | 1 | 1 | 1 |
| setgroups02 | - | - | - | 3 | 3 | 3 | 3 |
| setitimer01 | - | - | - | 18 | 18 | 18 | 18 |
| setitimer02 | - | - | - | 3 | 3 | 3 | 3 |
| setpgid02 | - | - | - | 3 | 3 | 3 | 3 |
| setpgid03 | - | - | - | 3 | 3 | 3 | 3 |
| setpgrp01 | - | - | - | 0 | 0 | 0 | 0 |
| setpgrp02 | - | - | - | 2 | 2 | 2 | 2 |
| setregid01 | - | - | - | 5 | 5 | 5 | 5 |
| setregid02 | - | - | - | 12 | 12 | 12 | 12 |
| setregid03 | - | - | - | 22 | 22 | 22 | 22 |
| setregid04 | - | - | - | 9 | 9 | 9 | 9 |
| setresgid01 | - | - | - | 0 | 0 | 0 | 0 |
| setresgid02 | - | - | - | 6 | 6 | 6 | 6 |
| setresgid03 | - | - | - | 4 | 4 | 4 | 4 |
| setresgid04 | - | - | - | 0 | 0 | 0 | 0 |
| setresuid01 | - | - | - | 9 | 9 | 9 | 9 |
| setresuid02 | - | - | - | 4 | 4 | 4 | 4 |
| setresuid03 | - | - | - | 3 | 3 | 3 | 3 |
| setresuid04 | - | - | - | 3 | 3 | 3 | 3 |
| setresuid05 | - | - | - | 2 | 2 | 2 | 2 |
| setreuid01 | - | - | - | 7 | 7 | 7 | 7 |
| setreuid02 | - | - | - | 7 | 7 | 7 | 7 |
| setreuid03 | - | - | - | 14 | 14 | 14 | 14 |
| setreuid04 | - | - | - | 3 | 3 | 3 | 3 |
| setreuid05 | - | - | - | 14 | 14 | 14 | 14 |
| setreuid06 | - | - | - | 3 | 3 | 3 | 3 |
| setreuid07 | - | - | - | 3 | 3 | 3 | 3 |
| setrlimit04 | - | - | - | 1 | 1 | 1 | 1 |
| setrlimit05 | - | - | - | 1 | 1 | 1 | 1 |
| setsid01 | - | - | - | 0 | 0 | 0 | 0 |
| settimeofday01 | - | - | - | 1 | 1 | 1 | 1 |
| settimeofday02 | - | - | - | 3 | 3 | 3 | 3 |
| setuid01 | - | - | - | 1 | 1 | 1 | 1 |
| setuid03 | - | - | - | 1 | 1 | 1 | 1 |
| setuid04 | - | - | - | 2 | 2 | 2 | 2 |
| shmat01 | - | - | - | 4 | 4 | 4 | 4 |
| shmat02 | - | - | - | 0 | 1 | 0 | 0 |
| shmat03 | - | - | - | 1 | 1 | 1 | 1 |
| shmat04 | - | - | - | 1 | 1 | 1 | 1 |
| shmdt01 | - | - | - | 2 | 2 | 2 | 2 |
| shmdt02 | - | - | - | 0 | 1 | 0 | 0 |
| shmem_2nstest | - | - | - | 1 | 1 | 1 | 1 |
| shmget04 | - | - | - | 3 | 3 | 3 | 3 |
| shmnstest | - | - | - | 1 | 1 | 1 | 1 |
| shmt02 | - | - | - | 0 | 0 | 0 | 0 |
| shmt03 | - | - | - | 0 | 0 | 0 | 0 |
| shmt05 | - | - | - | 0 | 0 | 0 | 0 |
| shmt07 | - | - | - | 0 | 0 | 0 | 0 |
| shmt08 | - | - | - | 0 | 0 | 0 | 0 |
| shmt10 | - | - | - | 0 | 0 | 0 | 0 |
| sigaction02 | - | - | - | 0 | 0 | 0 | 0 |
| sigaltstack01 | - | - | - | 0 | 0 | 0 | 0 |
| sighold02 | - | - | - | 1 | 1 | 1 | 1 |
| signal02 | - | - | - | 3 | 3 | 3 | 3 |
| signal03 | - | - | - | 31 | 31 | 31 | 31 |
| signal04 | - | - | - | 28 | 28 | 28 | 28 |
| signal05 | - | - | - | 31 | 31 | 31 | 31 |
| signalfd01 | - | - | - | 0 | 0 | 0 | 0 |
| signalfd4_01 | - | - | - | 0 | 0 | 0 | 0 |
| signalfd4_02 | - | - | - | 0 | 0 | 0 | 0 |
| sigprocmask01 | - | - | - | 0 | 0 | 0 | 0 |
| sigsuspend01 | - | - | - | 1 | 1 | 1 | 1 |
| sigwait01 | - | - | - | 3 | 4 | 3 | 3 |
| socket02 | - | - | - | 4 | 4 | 4 | 4 |
| socketpair02 | - | - | - | 4 | 4 | 4 | 4 |
| splice01 | - | - | - | 1 | 1 | 1 | 1 |
| splice02 | - | - | - | 1 | 1 | 1 | 1 |
| splice04 | - | - | - | 1 | 1 | 1 | 1 |
| splice05 | - | - | - | 1 | 1 | 1 | 1 |
| splice08 | - | - | - | 36 | 36 | 36 | 36 |
| splice09 | - | - | - | 2 | 2 | 2 | 2 |
| stat01 | - | - | - | 12 | 12 | 12 | 12 |
| stat01_64 | - | - | - | 12 | 12 | 12 | 12 |
| stat02 | - | - | - | 2 | 2 | 2 | 2 |
| stat02_64 | - | - | - | 2 | 2 | 2 | 2 |
| statfs01 | - | - | - | 1 | 1 | 1 | 1 |
| statfs01_64 | - | - | - | 1 | 1 | 1 | 1 |
| statfs02 | - | - | - | 6 | 6 | 6 | 6 |
| statfs02_64 | - | - | - | 6 | 6 | 6 | 6 |
| statfs03 | - | - | - | 1 | 1 | 1 | 1 |
| statfs03_64 | - | - | - | 1 | 1 | 1 | 1 |
| statvfs01 | - | - | - | 3 | 3 | 3 | 3 |
| statvfs02 | - | - | - | 5 | 5 | 5 | 5 |
| statx02 | - | - | - | 5 | 5 | 5 | 5 |
| statx03 | - | - | - | 7 | 7 | 7 | 7 |
| stream01 | - | - | - | 0 | 0 | 0 | 0 |
| stream03 | - | - | - | 0 | 0 | 0 | 0 |
| stream04 | - | - | - | 0 | 0 | 0 | 0 |
| stream05 | - | - | - | 0 | 0 | 0 | 0 |
| string01 | - | - | - | 0 | 0 | 0 | 0 |
| symlink01 | - | - | - | 0 | 0 | 0 | 0 |
| symlink02 | - | - | - | 1 | 1 | 1 | 1 |
| symlink04 | - | - | - | 2 | 2 | 2 | 2 |
| sysinfo01 | - | - | - | 0 | 0 | 0 | 0 |
| sysinfo02 | - | - | - | 0 | 0 | 0 | 0 |
| tgkill01 | - | - | - | 1 | 1 | 1 | 1 |
| time01 | - | - | - | 2 | 2 | 2 | 2 |
| timer_delete01 | - | - | - | 8 | 8 | 8 | 8 |
| timer_delete02 | - | - | - | 1 | 1 | 1 | 1 |
| timer_getoverrun01 | - | - | - | 2 | 2 | 2 | 2 |
| timer_gettime01 | - | - | - | 3 | 3 | 3 | 3 |
| timer_settime01 | - | - | - | 32 | 32 | 32 | 32 |
| timer_settime02 | - | - | - | 48 | 48 | 48 | 48 |
| timer_settime03 | - | - | - | 1 | 1 | 1 | 1 |
| timerfd02 | - | - | - | 6 | 6 | 6 | 6 |
| timerfd_create01 | - | - | - | 2 | 2 | 2 | 2 |
| times01 | - | - | - | 1 | 1 | 1 | 1 |
| tkill01 | - | - | - | 2 | 2 | 2 | 2 |
| truncate02 | - | - | - | 2 | 2 | 2 | 2 |
| truncate02_64 | - | - | - | 2 | 2 | 2 | 2 |
| umask01 | - | - | - | 1 | 1 | 1 | 1 |
| uname01 | - | - | - | 2 | 2 | 2 | 2 |
| uname02 | - | - | - | 1 | 1 | 1 | 1 |
| utime01 | - | - | - | 3 | 3 | 3 | 3 |
| utime02 | - | - | - | 3 | 3 | 3 | 3 |
| utime03 | - | - | - | 1 | 1 | 1 | 1 |
| utime04 | - | - | - | 3 | 3 | 3 | 3 |
| utime05 | - | - | - | 3 | 3 | 3 | 3 |
| utime07 | - | - | - | 5 | 5 | 5 | 5 |
| utsname01 | - | - | - | 1 | 1 | 1 | 1 |
| vfork01 | - | - | - | 0 | 0 | 0 | 0 |
| vfork02 | - | - | - | 0 | 0 | 0 | 0 |
| wait01 | - | - | - | 1 | 1 | 1 | 1 |
| wait02 | - | - | - | 1 | 1 | 1 | 1 |
| wait401 | - | - | - | 3 | 3 | 3 | 3 |
| wait402 | - | - | - | 1 | 1 | 1 | 1 |
| wait403 | - | - | - | 1 | 1 | 1 | 1 |
| waitid01 | - | - | - | 5 | 5 | 5 | 5 |
| waitid02 | - | - | - | 1 | 1 | 1 | 1 |
| waitid03 | - | - | - | 1 | 1 | 1 | 1 |
| waitid04 | - | - | - | 2 | 2 | 2 | 2 |
| waitid05 | - | - | - | 6 | 6 | 6 | 6 |
| waitid06 | - | - | - | 6 | 6 | 6 | 6 |
| waitid07 | - | - | - | 5 | 5 | 5 | 5 |
| waitid08 | - | - | - | 10 | 10 | 10 | 10 |
| waitid09 | - | - | - | 1 | 1 | 1 | 1 |
| waitid10 | - | - | - | 5 | 5 | 5 | 5 |
| waitid11 | - | - | - | 5 | 5 | 5 | 5 |
| waitpid03 | - | - | - | 2 | 2 | 2 | 2 |
| waitpid04 | - | - | - | 4 | 4 | 4 | 4 |
| waitpid06 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid07 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid08 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid09 | - | - | - | 4 | 4 | 4 | 4 |
| waitpid10 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid11 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid12 | - | - | - | 1 | 1 | 1 | 1 |
| waitpid13 | - | - | - | 1 | 1 | 1 | 1 |
| write01 | - | - | - | 1 | 1 | 1 | 1 |
| write02 | - | - | - | 2 | 2 | 2 | 2 |
| write03 | - | - | - | 1 | 1 | 1 | 1 |
| write05 | - | - | - | 3 | 3 | 3 | 3 |
| write06 | - | - | - | 2 | 2 | 2 | 2 |
| writev01 | - | - | - | 6 | 6 | 6 | 6 |
| writev02 | - | - | - | 0 | 0 | 0 | 0 |
| writev05 | - | - | - | 0 | 0 | 0 | 0 |
| writev06 | - | - | - | 0 | 0 | 0 | 0 |
| writev07 | - | - | - | 8 | 8 | 8 | 8 |
| 总分 |  |  | 939 |  |  | 4254 | 5193 |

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
