# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-10 00:46:21 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-10 01:56:02.118492+08:00 |
| 评测结束 | 2026-12-10 03:58:45.393421+08:00 |
| 源码版本 | 平台页面未显示提交哈希；实际加载的 ELF 哈希未核实 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 89 | 88 | 92 | 92 | 361 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 4.223952738990333 | 4.0 | 0.0 | 4.076262083780881 | 12.300214822771213 |
| iozone | 20.0 | 20.0 | 20.0 | 20.0 | 80.0 |
| iperf | 6.0 | 6.0 | 6.0 | 6.0 | 24.0 |
| libcbench | 31.175875997345667 | 28.489707996775884 | 29.06310860389728 | 27.0 | 115.72869259801882 |
| libctest | - | - | 215 | 215 | 430 |
| lmbench | 43.03491176213899 | 41.14333549618382 | 43.93934811107966 | 41.22868792267436 | 169.34628329207683 |
| ltp | 0 | 0 | 274 | 275 | 549 |
| lua | 9 | 9 | 9 | 9 | 36 |
| netperf | 5.0 | 5.0 | 5.0 | 5.0 | 20.0 |
| 总分 | 261.434740498475 | 255.6330434929597 | 748.0024567149769 | 748.3049500064552 | 1551.5650235873602 |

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
| test_pipe | 0 | 4 | 0 | 1 | 4 | 1 | 1 |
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
| 总分 |  |  | 88 |  |  | 89 | 177 |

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
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.0 | 1862.0 | 1.223952738990333 | 2.223952738990333 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.0 | 1558.125 | 1.0 | 2.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 1.0 | 2.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 1.0 | 2.0 |
| 总分 |  | 4.0 |  | 4.223952738990333 | 8.223952738990333 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.0762620837808807 | 1862.0 | 0.0 | 1.0762620837808807 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.0 | 1558.125 | 0.0 | 1.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 0.0 | 1.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 0.0 | 1.0 |
| 总分 |  | 4.076262083780881 |  | 0.0 | 4.076262083780881 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 1916.8 | 7123.18 | 1.0 | 1039.99 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 326.14 | 3204.25 | 1.0 | 341.04 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 1454.82 | 14183.61 | 1.0 | 2060.52 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 406.89 | 3724.0 | 1.0 | 405.13 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 462.64 | 3609.25 | 1.0 | 385.97 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 1037.26 | 8305.9 | 1.0 | 907.05 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 374.95 | 3401.72 | 1.0 | 435.4 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 758.28 | 11082.03 | 1.0 | 624.33 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 428.65 | 7140.81 | 1.0 | 318.3 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 1163.07 | 7196.32 | 1.0 | 1339.6 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 352.18 | 3331.39 | 1.0 | 383.87 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 1473.07 | 10743.42 | 1.0 | 1801.97 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 1129.44 | 4906.05 | 1.0 | 1055.88 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 387.61 | 3468.09 | 1.0 | 367.8 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 1234.08 | 7004.64 | 1.0 | 1234.6 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 1378.19 | 11848.11 | 1.0 | 792.94 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 302.54 | 3524.04 | 1.0 | 345.03 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 1945.17 | 13064.75 | 1.0 | 1528.11 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 937.35 | 13135.64 | 1.0 | 1480.38 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 1171.85 | 7471.07 | 1.0 | 1242.22 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 1522.07 | 7123.18 | 1.0 | 1246.92 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 424.47 | 3204.25 | 1.0 | 274.68 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 312.75 | 14183.61 | 1.0 | 1540.43 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 218.62 | 3724.0 | 1.0 | 343.79 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 466.65 | 3609.25 | 1.0 | 346.61 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 1356.93 | 8305.9 | 1.0 | 1241.23 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 335.97 | 3401.72 | 1.0 | 397.77 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 681.98 | 11082.03 | 1.0 | 726.61 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 387.74 | 7140.81 | 1.0 | 286.29 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 1177.07 | 7196.32 | 1.0 | 1053.46 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 379.71 | 3331.39 | 1.0 | 373.49 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 1627.63 | 10743.42 | 1.0 | 888.89 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 1026.57 | 4906.05 | 1.0 | 286.45 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 364.29 | 3468.09 | 1.0 | 266.04 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 1262.95 | 7004.64 | 1.0 | 1263.7 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 1309.26 | 11848.11 | 1.0 | 1629.55 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 385.75 | 3524.04 | 1.0 | 393.42 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 1997.3 | 13064.75 | 1.0 | 1916.58 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 1597.59 | 13135.64 | 1.0 | 1872.95 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 1260.59 | 7471.07 | 1.0 | 1071.17 | 7471.07 | 1.0 | 2.0 |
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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9428959133600034 | 2.9428959133600037 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9798856710575348 | 2.9798856710575348 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0065200736586606 | 1.006433722 | 1.0 | 2.0065200736586606 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.18858791675517 | 2.18858791675517 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.2782991333067175 | 0.083251251 | 1.3453840111063315 | 2.6236831444130493 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.0 | 0.767822967 | 1.1148681281892419 | 2.114868128189242 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.0 | 0.765147171 | 1.276740892504718 | 2.276740892504718 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.0 | 2.0 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.358079747411704 | 0.036977802 | 1.5027854819494137 | 2.8608652293611176 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.8468090423988048 | 0.109599811 | 1.8247279824232545 | 3.6715370248220593 |
| 总分 |  | 28.489707996775884 |  | 31.175875997345667 | 59.665583994121555 |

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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.969711774441346 | 2.969711774441346 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.9830756204136544 | 2.983075620413654 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0 | 1.006433722 | 1.0 | 2.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.0 | 2.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.0 | 0.083251251 | 1.0 | 2.0 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.0 | 0.767822967 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.0 | 0.765147171 | 1.1103212090422798 | 2.11032120904228 |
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
| 总分 |  | 27.0 |  | 29.06310860389728 | 56.063108603897284 |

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
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.672160174084635 | 978.2374643 | 1.6397830661166184 | 3.3119432402012534 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.0 | 127.244 | 1.0 | 2.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.0 | 141.9106 | 1.0 | 2.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.584487940133707 | 920010.2 | 1.4328171578967277 | 3.017305098030435 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.0 | 2004.3333 | 1.0 | 2.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.0 | 4409.188 | 1.0 | 2.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.0 | 56.05561 | 1.0 | 2.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.1532604612965451 | 18.84948 | 1.6348811744408864 | 2.7881416357374316 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.0 | 25.89064 | 1.0 | 2.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.0 | 29.54674 | 1.1731338211931333 | 2.173133821193133 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.3426199915728185 | 501.2352 | 1.7929514926326005 | 3.135571484205419 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.0 | 16.8192 | 1.3703564973363775 | 2.3703564973363775 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.7695390899374848 | 425.2565 | 1.9058053198481386 | 3.675344409785623 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.0 | 9.25013 | 1.4265918424930244 | 2.4265918424930244 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.0 | 16.87553 | 1.0377428145960454 | 2.0377428145960454 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.0 | 1037.403 | 1.0 | 2.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.0 | 187.0208 | 1.0 | 2.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.0 | 40.77077 | 1.0 | 2.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.0 | 43.86385 | 1.0 | 2.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.0 | 41.24 | 1.0 | 2.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.0 | 47.74923 | 1.0 | 2.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.0 | 41.58071 | 1.0 | 2.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.9671964670678912 | 8703.026 | 1.9331669237803035 | 3.9003633908481947 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.0 | 41.04231 | 1.0 | 2.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.8765099216161836 | 2952.14 | 1.8237244846111635 | 3.700234406227347 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 1.0 | 2.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 1.0 | 2.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.777561450474568 | 4109.0 | 1.8639571671939645 | 3.641518617668533 |
| 总分 |  | 41.14333549618382 |  | 43.03491176213899 | 84.17824725832281 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.6367313531032182 | 978.2374643 | 1.6650961428527657 | 3.301827495955984 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.0 | 127.244 | 1.0 | 2.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.0 | 141.9106 | 1.0 | 2.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.7241717537479475 | 920010.2 | 1.5934058665871313 | 3.317577620335079 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.0 | 2004.3333 | 1.0 | 2.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.0 | 4409.188 | 1.0 | 2.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.0 | 56.05561 | 1.0 | 2.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.0 | 18.84948 | 1.6106417789774572 | 2.610641778977457 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.0 | 25.89064 | 1.1751459214604196 | 2.1751459214604196 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.0 | 29.54674 | 1.2518700878675617 | 2.2518700878675615 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.4824337955514697 | 501.2352 | 1.7796244158431012 | 3.262058211394571 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.0 | 16.8192 | 1.3727287861491628 | 2.372728786149163 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.776978364822172 | 425.2565 | 1.892645027177715 | 3.6696233919998873 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.0 | 9.25013 | 1.575378940620294 | 2.5753789406202943 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.0 | 16.87553 | 1.3566068739766988 | 2.3566068739766988 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.0 | 1037.403 | 1.0 | 2.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.0 | 187.0208 | 1.0 | 2.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.0 | 40.77077 | 1.0 | 2.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.0 | 43.86385 | 1.0 | 2.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.0 | 41.24 | 1.0 | 2.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.0 | 47.74923 | 1.0 | 2.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.0 | 41.58071 | 1.0 | 2.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.970232192802825 | 8703.026 | 1.9428405706245162 | 3.9130727634273414 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.0 | 41.04231 | 1.0 | 2.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.8873495159443658 | 2952.14 | 1.855999376723326 | 3.743348892667692 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 1.0 | 2.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 1.0 | 2.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.7507909467023608 | 4109.0 | 1.8673643222195182 | 3.618155268921879 |
| 总分 |  | 41.22868792267436 |  | 43.93934811107966 | 85.16803603375403 |

### ltp-glibc

| 测试点 | 总分 |
| --- | --- |
| 总分 | 0 |

### ltp-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| abort01 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| abs01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| accept01 | 5 | 5 | 5 | 5 | 5 | 5 | 10 |
| accept02 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| accept03 | 22 | 23 | 22 | 23 | 23 | 23 | 45 |
| accept4_01 | 8 | 9 | 8 | 8 | 9 | 8 | 16 |
| access01 | 199 | 199 | 199 | 199 | 199 | 199 | 398 |
| access02 | 16 | 16 | 16 | 16 | 16 | 16 | 32 |
| access03 | 8 | 8 | 8 | 8 | 8 | 8 | 16 |
| access04 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| acct01 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| acct02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acct02_helper | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acl1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| add_ipv6addr | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| add_key01 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| add_key02 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| add_key03 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| add_key04 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| add_key05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| adjtimex01 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| adjtimex02 | 0 | 2 | 0 | 0 | 2 | 0 | 0 |
| adjtimex03 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg01 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg02 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg03 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg04 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg05 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg06 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| af_alg07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aio-stress | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aio01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aio02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aiocp | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aiodio_append | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| aiodio_sparse | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| alarm02 | 6 | 6 | 6 | 6 | 6 | 6 | 12 |
| alarm03 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| alarm05 | 3 | 3 | 3 | 3 | 3 | 3 | 6 |
| alarm06 | 2 | 2 | 2 | 0 | 2 | 0 | 2 |
| alarm07 | 2 | 2 | 2 | 2 | 2 | 2 | 4 |
| ar01.sh | - | - | - | 0 | 1 | 0 | 0 |
| arch_prctl01 | - | - | - | 0 | 0 | 0 | 0 |
| arping01.sh | - | - | - | 0 | 1 | 0 | 0 |
| asapi_01 | - | - | - | 0 | 0 | 0 | 0 |
| asapi_02 | - | - | - | 0 | 1 | 0 | 0 |
| asapi_03 | - | - | - | 0 | 0 | 0 | 0 |
| ask_password.sh | - | - | - | 0 | 0 | 0 | 0 |
| aslr01 | - | - | - | 0 | 0 | 0 | 0 |
| assign_password.sh | - | - | - | 0 | 0 | 0 | 0 |
| 总分 |  |  | 275 |  |  | 274 | 549 |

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
