# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-15 00:36:27 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-15 05:02:54.335316+08:00 |
| 评测结束 | 2026-12-15 07:10:15.044237+08:00 |
| 源码版本 | `5d0c073177482b99878f9cedde6187070237de98`（据 `contest/oskernel-2026` 的 reflog 中 2026-12-15 00:28:04 +08:00 的推送记录推定，平台未显示提交哈希） |
| 内核版本 | 实际加载的 ELF 哈希未核实 |
| 总分口径 | 总分按平台公布值记录，与分项之和不同 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 92 | 92 | 92 | 92 | 368 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 4.0 | 4.0 | 0.0 | 4.0 | 12.0 |
| iozone | 20.0 | 20.0 | 20.0 | 20.0 | 80.0 |
| iperf | 4.0 | 6.0 | 3.0 | 5.0 | 18.0 |
| libcbench | 27.0 | 28.008602725859856 | 27.833632750382144 | 27.0 | 109.842235476242 |
| libctest | - | - | 203 | 215 | 418 |
| lmbench | 0.0 | 40.10523636668301 | 0.0 | 40.73316790794778 | 80.83840427463079 |
| ltp | 0 | 0 | 0 | 586 | 586 |
| lua | 0 | 9 | 0 | 9 | 18 |
| netperf | 0.0 | 5.0 | 0.0 | 5.0 | 10.0 |
| 总分 | 201.0 | 258.1138390925429 | 399.83363275038215 | 1057.7331679079477 | 1422.6570328841626 |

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
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 1.0 | 2.0 |
| 总分 |  | 4.0 |  | 4.0 | 8.0 |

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
| iozone fwrite/fread 4 freaders (kb/sec) | 687.52 | 7123.18 | 1.0 | 147.01 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 267.51 | 3204.25 | 1.0 | 47.8 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 926.07 | 14183.61 | 1.0 | 254.03 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 191.28 | 3724.0 | 1.0 | 17.67 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 214.05 | 3609.25 | 1.0 | 40.1 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 793.6 | 8305.9 | 1.0 | 210.56 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 268.92 | 3401.72 | 1.0 | 24.67 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 397.54 | 11082.03 | 1.0 | 57.19 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 335.27 | 7140.81 | 1.0 | 35.65 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 915.84 | 7196.32 | 1.0 | 109.36 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 240.9 | 3331.39 | 1.0 | 33.5 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 982.93 | 10743.42 | 1.0 | 145.12 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 247.79 | 4906.05 | 1.0 | 106.92 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 201.01 | 3468.09 | 1.0 | 44.59 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 850.84 | 7004.64 | 1.0 | 147.65 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 1087.14 | 11848.11 | 1.0 | 172.86 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 306.46 | 3524.04 | 1.0 | 32.97 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 939.21 | 13064.75 | 1.0 | 149.3 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 617.28 | 13135.64 | 1.0 | 143.46 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 584.64 | 7471.07 | 1.0 | 95.66 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 1448.46 | 7123.18 | 1.0 | 286.45 | 7123.18 | 1.0 | 2.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 343.16 | 3204.25 | 1.0 | 50.88 | 3204.25 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 1926.55 | 14183.61 | 1.0 | 150.7 | 14183.61 | 1.0 | 2.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 326.52 | 3724.0 | 1.0 | 36.61 | 3724.0 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 408.96 | 3609.25 | 1.0 | 64.49 | 3609.25 | 1.0 | 2.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 683.13 | 8305.9 | 1.0 | 177.51 | 8305.9 | 1.0 | 2.0 |
| iozone random-read 4 initial writers (kb/sec) | 380.59 | 3401.72 | 1.0 | 39.84 | 3401.72 | 1.0 | 2.0 |
| iozone random-read 4 random readers (kb/sec) | 794.38 | 11082.03 | 1.0 | 77.2 | 11082.03 | 1.0 | 2.0 |
| iozone random-read 4 random writers (kb/sec) | 291.46 | 7140.81 | 1.0 | 71.28 | 7140.81 | 1.0 | 2.0 |
| iozone random-read 4 rewriters (kb/sec) | 1270.65 | 7196.32 | 1.0 | 180.5 | 7196.32 | 1.0 | 2.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 316.23 | 3331.39 | 1.0 | 78.47 | 3331.39 | 1.0 | 2.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 1535.92 | 10743.42 | 1.0 | 195.39 | 10743.42 | 1.0 | 2.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 1059.05 | 4906.05 | 1.0 | 243.67 | 4906.05 | 1.0 | 2.0 |
| iozone stride-read 4 initial writers (kb/sec) | 218.48 | 3468.09 | 1.0 | 74.63 | 3468.09 | 1.0 | 2.0 |
| iozone stride-read 4 rewriters (kb/sec) | 424.51 | 7004.64 | 1.0 | 232.33 | 7004.64 | 1.0 | 2.0 |
| iozone stride-read 4 stride readers (kb/sec) | 873.22 | 11848.11 | 1.0 | 185.56 | 11848.11 | 1.0 | 2.0 |
| iozone write/read 4 initial writers (kb/sec) | 387.25 | 3524.04 | 1.0 | 40.45 | 3524.04 | 1.0 | 2.0 |
| iozone write/read 4 re-readers (kb/sec) | 1508.76 | 13064.75 | 1.0 | 83.49 | 13064.75 | 1.0 | 2.0 |
| iozone write/read 4 readers (kb/sec) | 1548.57 | 13135.64 | 1.0 | 147.4 | 13135.64 | 1.0 | 2.0 |
| iozone write/read 4 rewriters (kb/sec) | 1233.83 | 7471.07 | 1.0 | 143.36 | 7471.07 | 1.0 | 2.0 |
| 总分 |  |  | 20.0 |  |  | 20.0 | 40.0 |

### iperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 1.0 | 393.0 | 0.0 | 1.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 0.0 | 1.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 1.0 | 2.0 |
| 总分 |  | 6.0 |  | 4.0 | 10.0 |

### iperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 1.0 | 796.0 | 1.0 | 2.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 0.0 | 393.0 | 0.0 | 0.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 1.0 | 1310.72 | 1.0 | 2.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 1.0 | 442.0 | 0.0 | 1.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 1.0 | 792.0 | 1.0 | 2.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 1.0 | 381.0 | 0.0 | 1.0 |
| 总分 |  | 5.0 |  | 3.0 | 8.0 |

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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.0 | 2.0 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.0 | 2.0 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.0 | 1.006433722 | 1.0 | 2.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0111741636338674 | 0.088259223 | 1.0 | 2.0111741636338674 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.1305043572258153 | 0.083251251 | 1.0 | 2.1305043572258153 |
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
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.159184745485954 | 0.036977802 | 1.0 | 2.159184745485954 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.707739459514214 | 0.109599811 | 1.0 | 2.707739459514214 |
| 总分 |  | 28.008602725859856 |  | 27.0 | 55.00860272585985 |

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
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.5420010184030712 | 2.542001018403071 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.0 | 1.284791557 | 1.291631731979073 | 2.291631731979073 |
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
| 总分 |  | 27.0 |  | 27.833632750382144 | 54.833632750382144 |

### libctest-musl

| 测试点 | rv / pass | rv / score | la / pass | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libctest dynamic argv | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic basename | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic clocale_mbfuncs | 1 | 1 | 0 | 0 | 1 |
| libctest dynamic clock_gettime | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic crypt | 0 | 0 | 0 | 0 | 0 |
| libctest dynamic daemon_failure | 1 | 1 | 0 | 0 | 1 |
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
| libctest dynamic fscanf | 1 | 1 | 0 | 0 | 1 |
| libctest dynamic ftello_unflushed_append | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic fwscanf | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic getpwnam_r_crash | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic getpwnam_r_errno | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic iconv_open | 1 | 1 | 0 | 0 | 1 |
| libctest dynamic iconv_roundtrips | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic inet_ntop_v4mapped | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic inet_pton | 1 | 1 | 0 | 0 | 1 |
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
| libctest dynamic pthread_cond_smasher | 1 | 1 | 0 | 0 | 1 |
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
| libctest dynamic sscanf_long | 1 | 1 | 0 | 0 | 1 |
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
| libctest dynamic swprintf | 1 | 1 | 0 | 0 | 1 |
| libctest dynamic syscall_sign_extend | 1 | 1 | 1 | 1 | 2 |
| libctest dynamic tgmath | 1 | 1 | 0 | 0 | 1 |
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
| libctest static clocale_mbfuncs | 1 | 1 | 0 | 0 | 1 |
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
| libctest static pthread_cond_smasher | 1 | 1 | 0 | 0 | 1 |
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
| libctest static sscanf_long | 1 | 1 | 0 | 0 | 1 |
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
| 总分 |  | 215 |  | 203 | 418 |

### lmbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.4347969484120688 | 978.2374643 | 0.0 | 1.4347969484120688 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.0 | 127.244 | 0.0 | 1.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.0 | 141.9106 | 0.0 | 1.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.5127749670601478 | 920010.2 | 0.0 | 1.5127749670601478 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.0 | 2004.3333 | 0.0 | 1.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.0 | 4409.188 | 0.0 | 1.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.0 | 56.05561 | 0.0 | 1.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.0 | 18.84948 | 0.0 | 1.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.0 | 25.89064 | 0.0 | 1.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.0 | 29.54674 | 0.0 | 1.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.0281071640619017 | 501.2352 | 0.0 | 1.0281071640619017 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.0 | 16.8192 | 0.0 | 1.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.6153641390548998 | 425.2565 | 0.0 | 1.6153641390548998 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.0 | 9.25013 | 0.0 | 1.0 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.0 | 16.87553 | 0.0 | 1.0 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 0.0 | 1.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 0.0 | 1.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.0 | 1037.403 | 0.0 | 1.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.0 | 187.0208 | 0.0 | 1.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.0 | 40.77077 | 0.0 | 1.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.0 | 43.86385 | 0.0 | 1.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.0 | 41.24 | 0.0 | 1.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.0 | 47.74923 | 0.0 | 1.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.0 | 41.58071 | 0.0 | 1.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.951636361881488 | 8703.026 | 0.0 | 1.951636361881488 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.0 | 41.04231 | 0.0 | 1.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.825394459612349 | 2952.14 | 0.0 | 1.825394459612349 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 0.0 | 1.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 0.0 | 1.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 0.0 | 1.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 0.0 | 1.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 0.0 | 1.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 0.0 | 1.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 0.0 | 1.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 0.0 | 1.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.7371623266001461 | 4109.0 | 0.0 | 1.7371623266001461 |
| 总分 |  | 40.10523636668301 |  | 0.0 | 40.10523636668301 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.3731255217885034 | 978.2374643 | 0.0 | 1.3731255217885034 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.0 | 127.244 | 0.0 | 1.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.0 | 141.9106 | 0.0 | 1.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.6860646218922355 | 920010.2 | 0.0 | 1.6860646218922355 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.0 | 2004.3333 | 0.0 | 1.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.0 | 4409.188 | 0.0 | 1.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.0 | 56.05561 | 0.0 | 1.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.0 | 18.84948 | 0.0 | 1.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.0 | 25.89064 | 0.0 | 1.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.0 | 29.54674 | 0.0 | 1.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.4693491199341149 | 501.2352 | 0.0 | 1.4693491199341149 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.0 | 16.8192 | 0.0 | 1.0 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.7255658643665646 | 425.2565 | 0.0 | 1.7255658643665646 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.0 | 9.25013 | 0.0 | 1.0 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.0 | 16.87553 | 0.0 | 1.0 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 0.0 | 1.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 0.0 | 1.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.0 | 1037.403 | 0.0 | 1.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.0 | 187.0208 | 0.0 | 1.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.0 | 40.77077 | 0.0 | 1.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.0 | 43.86385 | 0.0 | 1.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.0 | 41.24 | 0.0 | 1.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.0 | 47.74923 | 0.0 | 1.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.0 | 41.58071 | 0.0 | 1.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.941483571346334 | 8703.026 | 0.0 | 1.941483571346334 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.0 | 41.04231 | 0.0 | 1.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.8213465486054186 | 2952.14 | 0.0 | 1.8213465486054186 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 0.0 | 1.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 0.0 | 1.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 0.0 | 1.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 0.0 | 1.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 0.0 | 1.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 0.0 | 1.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 0.0 | 1.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 0.0 | 1.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.716232660014602 | 4109.0 | 0.0 | 1.716232660014602 |
| 总分 |  | 40.73316790794778 |  | 0.0 | 40.73316790794778 |

### ltp-glibc

| 测试点 | 总分 |
| --- | --- |
| 总分 | 0 |

### ltp-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| abort01 | 2 | 2 | 2 | - | - | - | 2 |
| abs01 | 0 | 0 | 0 | - | - | - | 0 |
| accept01 | 5 | 5 | 5 | - | - | - | 5 |
| accept02 | 0 | 1 | 0 | - | - | - | 0 |
| accept03 | 22 | 23 | 22 | - | - | - | 22 |
| accept4_01 | 8 | 9 | 8 | - | - | - | 8 |
| access01 | 199 | 199 | 199 | - | - | - | 199 |
| access02 | 16 | 16 | 16 | - | - | - | 16 |
| access03 | 8 | 8 | 8 | - | - | - | 8 |
| access04 | 0 | 1 | 0 | - | - | - | 0 |
| acct01 | 0 | 1 | 0 | - | - | - | 0 |
| acct02 | 0 | 0 | 0 | - | - | - | 0 |
| acct02_helper | 0 | 0 | 0 | - | - | - | 0 |
| acl1 | 0 | 0 | 0 | - | - | - | 0 |
| add_ipv6addr | 0 | 0 | 0 | - | - | - | 0 |
| add_key01 | 0 | 1 | 0 | - | - | - | 0 |
| add_key02 | 0 | 1 | 0 | - | - | - | 0 |
| add_key03 | 0 | 1 | 0 | - | - | - | 0 |
| add_key04 | 0 | 1 | 0 | - | - | - | 0 |
| add_key05 | 0 | 0 | 0 | - | - | - | 0 |
| adjtimex01 | 0 | 1 | 0 | - | - | - | 0 |
| adjtimex02 | 0 | 2 | 0 | - | - | - | 0 |
| adjtimex03 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg01 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg02 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg03 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg04 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg05 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg06 | 0 | 1 | 0 | - | - | - | 0 |
| af_alg07 | 0 | 0 | 0 | - | - | - | 0 |
| aio-stress | 0 | 0 | 0 | - | - | - | 0 |
| aio01 | 0 | 0 | 0 | - | - | - | 0 |
| aio02 | 0 | 0 | 0 | - | - | - | 0 |
| aiocp | 0 | 0 | 0 | - | - | - | 0 |
| aiodio_append | 0 | 0 | 0 | - | - | - | 0 |
| aiodio_sparse | 0 | 0 | 0 | - | - | - | 0 |
| alarm02 | 6 | 6 | 6 | - | - | - | 6 |
| alarm03 | 2 | 2 | 2 | - | - | - | 2 |
| alarm05 | 3 | 3 | 3 | - | - | - | 3 |
| alarm06 | 2 | 2 | 2 | - | - | - | 2 |
| alarm07 | 2 | 2 | 2 | - | - | - | 2 |
| ar01.sh | 0 | 1 | 0 | - | - | - | 0 |
| arch_prctl01 | 0 | 0 | 0 | - | - | - | 0 |
| arping01.sh | 0 | 1 | 0 | - | - | - | 0 |
| asapi_01 | 0 | 0 | 0 | - | - | - | 0 |
| asapi_02 | 0 | 1 | 0 | - | - | - | 0 |
| asapi_03 | 0 | 0 | 0 | - | - | - | 0 |
| ask_password.sh | 0 | 0 | 0 | - | - | - | 0 |
| aslr01 | 0 | 0 | 0 | - | - | - | 0 |
| assign_password.sh | 0 | 0 | 0 | - | - | - | 0 |
| atof01 | 0 | 0 | 0 | - | - | - | 0 |
| autogroup01 | 0 | 1 | 0 | - | - | - | 0 |
| bbr01.sh | 0 | 1 | 0 | - | - | - | 0 |
| bbr02.sh | 0 | 1 | 0 | - | - | - | 0 |
| bind01 | 7 | 7 | 7 | - | - | - | 7 |
| bind02 | 1 | 1 | 1 | - | - | - | 1 |
| bind03 | 3 | 3 | 3 | - | - | - | 3 |
| bind04 | 1 | 2 | 1 | - | - | - | 1 |
| bind05 | 4 | 5 | 4 | - | - | - | 4 |
| bind06 | 0 | 0 | 0 | - | - | - | 0 |
| bind_noport01.sh | 0 | 1 | 0 | - | - | - | 0 |
| binfmt_misc01.sh | 0 | 1 | 0 | - | - | - | 0 |
| binfmt_misc02.sh | 0 | 1 | 0 | - | - | - | 0 |
| binfmt_misc_lib.sh | 0 | 0 | 0 | - | - | - | 0 |
| block_dev | 0 | 0 | 0 | - | - | - | 0 |
| bpf_map01 | 5 | 9 | 5 | - | - | - | 5 |
| bpf_prog01 | 1 | 2 | 1 | - | - | - | 1 |
| bpf_prog02 | 1 | 2 | 1 | - | - | - | 1 |
| bpf_prog03 | 0 | 2 | 0 | - | - | - | 0 |
| bpf_prog04 | 0 | 2 | 0 | - | - | - | 0 |
| bpf_prog05 | 1 | 2 | 1 | - | - | - | 1 |
| bpf_prog06 | 0 | 2 | 0 | - | - | - | 0 |
| bpf_prog07 | 0 | 2 | 0 | - | - | - | 0 |
| brk01 | 1 | 2 | 1 | - | - | - | 1 |
| brk02 | 1 | 2 | 1 | - | - | - | 1 |
| broken_ip-checksum.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-dstaddr.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-fragment.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-ihl.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-nexthdr.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-plen.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-protcol.sh | 0 | 1 | 0 | - | - | - | 0 |
| broken_ip-version.sh | 0 | 1 | 0 | - | - | - | 0 |
| busy_poll01.sh | 0 | 1 | 0 | - | - | - | 0 |
| busy_poll02.sh | 0 | 1 | 0 | - | - | - | 0 |
| busy_poll03.sh | 0 | 1 | 0 | - | - | - | 0 |
| busy_poll_lib.sh | 0 | 2 | 0 | - | - | - | 0 |
| cacheflush01 | 0 | 0 | 0 | - | - | - | 0 |
| can_bcm01 | 0 | 0 | 0 | - | - | - | 0 |
| can_filter | 0 | 0 | 0 | - | - | - | 0 |
| can_rcv_own_msgs | 0 | 0 | 0 | - | - | - | 0 |
| cap_bounds_r | 0 | 0 | 0 | - | - | - | 0 |
| cap_bounds_rw | 0 | 0 | 0 | - | - | - | 0 |
| cap_bset_inh_bounds | 0 | 0 | 0 | - | - | - | 0 |
| capget01 | 6 | 6 | 6 | - | - | - | 6 |
| capget02 | 5 | 5 | 5 | - | - | - | 5 |
| capset01 | 3 | 3 | 3 | - | - | - | 3 |
| capset02 | 0 | 1 | 0 | - | - | - | 0 |
| capset03 | 1 | 1 | 1 | - | - | - | 1 |
| capset04 | 1 | 1 | 1 | - | - | - | 1 |
| cfs_bandwidth01 | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_core01 | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_core02 | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_core03 | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_fj_common.sh | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_fj_function.sh | 0 | 2 | 0 | - | - | - | 0 |
| cgroup_fj_proc | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_fj_stress.sh | 0 | 2 | 0 | - | - | - | 0 |
| cgroup_lib.sh | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_regression_3_1.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_3_2.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_5_1.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_5_2.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_6_1.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_6_2.sh | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_fork_processes | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_getdelays | 0 | 0 | 0 | - | - | - | 0 |
| cgroup_regression_test.sh | 0 | 1 | 0 | - | - | - | 0 |
| cgroup_xattr | 0 | 0 | 0 | - | - | - | 0 |
| change_password.sh | 0 | 0 | 0 | - | - | - | 0 |
| chdir01 | 15 | 16 | 15 | - | - | - | 15 |
| chdir04 | 3 | 3 | 3 | - | - | - | 3 |
| check_envval | 0 | 0 | 0 | - | - | - | 0 |
| check_icmpv4_connectivity | 0 | 0 | 0 | - | - | - | 0 |
| check_icmpv6_connectivity | 0 | 0 | 0 | - | - | - | 0 |
| check_keepcaps | 0 | 0 | 0 | - | - | - | 0 |
| check_netem | 0 | 0 | 0 | - | - | - | 0 |
| check_pe | 0 | 0 | 0 | - | - | - | 0 |
| check_setkey | 0 | 0 | 0 | - | - | - | 0 |
| check_simple_capset | 0 | 0 | 0 | - | - | - | 0 |
| chmod01 | 32 | 32 | 32 | - | - | - | 32 |
| chmod03 | 4 | 4 | 4 | - | - | - | 4 |
| chmod05 | 0 | 1 | 0 | - | - | - | 0 |
| chmod06 | 0 | 1 | 0 | - | - | - | 0 |
| chmod07 | 0 | 1 | 0 | - | - | - | 0 |
| chown01 | 1 | 1 | 1 | - | - | - | 1 |
| chown01_16 | 0 | 1 | 0 | - | - | - | 0 |
| chown02 | 2 | 3 | 2 | - | - | - | 2 |
| chown02_16 | 0 | 1 | 0 | - | - | - | 0 |
| chown03 | 1 | 1 | 1 | - | - | - | 1 |
| chown03_16 | 0 | 1 | 0 | - | - | - | 0 |
| chown04 | 0 | 1 | 0 | - | - | - | 0 |
| chown04_16 | 0 | 1 | 0 | - | - | - | 0 |
| chown05 | 6 | 6 | 6 | - | - | - | 6 |
| chown05_16 | 0 | 1 | 0 | - | - | - | 0 |
| chroot01 | 0 | 1 | 0 | - | - | - | 0 |
| chroot02 | 2 | 2 | 2 | - | - | - | 2 |
| chroot03 | 5 | 5 | 5 | - | - | - | 5 |
| chroot04 | 0 | 1 | 0 | - | - | - | 0 |
| cleanup_lvm.sh | 0 | 1 | 0 | - | - | - | 0 |
| clock_adjtime01 | 0 | 4 | 0 | - | - | - | 0 |
| clock_adjtime02 | 0 | 4 | 0 | - | - | - | 0 |
| clock_getres01 | 44 | 44 | 44 | - | - | - | 44 |
| clock_gettime01 | 16 | 16 | 16 | - | - | - | 16 |
| clock_gettime02 | 10 | 10 | 10 | - | - | - | 10 |
| clock_gettime03 | 0 | 0 | 0 | - | - | - | 0 |
| clock_gettime04 | 0 | 6 | 0 | - | - | - | 0 |
| clock_nanosleep01 | 12 | 14 | 12 | - | - | - | 12 |
| clock_nanosleep02 | 0 | 7 | 0 | - | - | - | 0 |
| clock_nanosleep03 | 0 | 0 | 0 | - | - | - | 0 |
| clock_nanosleep04 | 4 | 4 | 4 | - | - | - | 4 |
| clock_settime01 | 0 | 6 | 0 | - | - | - | 0 |
| clock_settime02 | 0 | 4 | 0 | - | - | - | 0 |
| clock_settime03 | 0 | 4 | 0 | - | - | - | 0 |
| clone01 | 2 | 2 | 2 | - | - | - | 2 |
| clone02 | 0 | 0 | 0 | - | - | - | 0 |
| clone03 | 1 | 1 | 1 | - | - | - | 1 |
| clone04 | 0 | 1 | 0 | - | - | - | 0 |
| clone05 | 0 | 1 | 0 | - | - | - | 0 |
| clone06 | 1 | 1 | 1 | - | - | - | 1 |
| clone07 | 1 | 1 | 1 | - | - | - | 1 |
| clone08 | 2 | 4 | 2 | - | - | - | 2 |
| clone09 | 0 | 1 | 0 | - | - | - | 0 |
| clone301 | 7 | 7 | 7 | - | - | - | 7 |
| clone302 | 12 | 12 | 12 | - | - | - | 12 |
| clone303 | 0 | 1 | 0 | - | - | - | 0 |
| close01 | 3 | 3 | 3 | - | - | - | 3 |
| close02 | 1 | 1 | 1 | - | - | - | 1 |
| close_range01 | 4 | 4 | 4 | - | - | - | 4 |
| close_range02 | 11 | 11 | 11 | - | - | - | 11 |
| cmdlib.sh | 0 | 0 | 0 | - | - | - | 0 |
| cn_pec.sh | 0 | 1 | 0 | - | - | - | 0 |
| confstr01 | 32 | 32 | 32 | - | - | - | 32 |
| connect01 | 0 | 0 | 0 | - | - | - | 0 |
| connect02 | 0 | 1 | 0 | - | - | - | 0 |
| copy_file_range01 | 4 | 4 | 4 | - | - | - | 4 |
| copy_file_range02 | 0 | 1 | 0 | - | - | - | 0 |
| copy_file_range03 | 0 | 1 | 0 | - | - | - | 0 |
| cp_tests.sh | 6 | 7 | 6 | - | - | - | 6 |
| cpio_tests.sh | 2 | 3 | 2 | - | - | - | 2 |
| cpuacct.sh | 0 | 2 | 0 | - | - | - | 0 |
| cpuacct_task | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_def_task01 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_def_task02 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_def_task03 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_def_task04 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_fj_cpu-hog | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_fj_simple_echo | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_latency_check_task | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_latency_test | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_test01 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_test02 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_test03 | 0 | 0 | 0 | - | - | - | 0 |
| cpuctl_test04 | 0 | 0 | 0 | - | - | - | 0 |
| cpufreq_boost | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug01.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug02.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug03.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug04.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug05.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug06.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug07.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_do_disk_write_loop | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_do_kcompile_loop | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_do_spin_loop | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_hotplug.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_report_proc_interrupts | 0 | 0 | 0 | - | - | - | 0 |
| cpuhotplug_testsuite.sh | 0 | 0 | 0 | - | - | - | 0 |
| cpuset01 | 0 | 0 | 0 | - | - | - | 0 |
| crash01 | 0 | 0 | 0 | - | - | - | 0 |
| crash02 | 0 | 0 | 0 | - | - | - | 0 |
| creat01 | 6 | 6 | 6 | - | - | - | 6 |
| creat03 | 1 | 1 | 1 | - | - | - | 1 |
| creat04 | 2 | 2 | 2 | - | - | - | 2 |
| creat05 | 1 | 1 | 1 | - | - | - | 1 |
| creat06 | 0 | 1 | 0 | - | - | - | 0 |
| creat07 | 0 | 1 | 0 | - | - | - | 0 |
| creat07_child | 0 | 0 | 0 | - | - | - | 0 |
| creat08 | 9 | 9 | 9 | - | - | - | 9 |
| creat09 | 4 | 8 | 4 | - | - | - | 4 |
| create_datafile | 0 | 0 | 0 | - | - | - | 0 |
| create_file | 0 | 0 | 0 | - | - | - | 0 |
| crypto_user01 | 0 | 1 | 0 | - | - | - | 0 |
| crypto_user02 | 0 | 1 | 0 | - | - | - | 0 |
| cve-2014-0196 | 0 | 1 | 0 | - | - | - | 0 |
| cve-2015-3290 | 0 | 0 | 0 | - | - | - | 0 |
| cve-2016-10044 | 0 | 1 | 0 | - | - | - | 0 |
| cve-2016-7042 | 0 | 1 | 0 | - | - | - | 0 |
| cve-2016-7117 | 0 | 1 | 0 | - | - | - | 0 |
| cve-2017-16939 | 0 | 0 | 0 | - | - | - | 0 |
| cve-2017-17052 | 0 | 0 | 0 | - | - | - | 0 |
| 总分 |  |  | 586 |  |  | 0 | 586 |

### lua-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua file_io.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua max_min.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua random.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua remove.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua round_num.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua sin30.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua sort.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua strings.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| 总分 |  |  | 9 |  |  | 0 | 9 |

### lua-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua file_io.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua max_min.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua random.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua remove.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua round_num.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua sin30.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua sort.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| lua strings.lua | 1 | 1 | 1 | 0 | 1 | 0 | 1 |
| 总分 |  |  | 9 |  |  | 0 | 9 |

### netperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.0 | 390.53 | 0.0 | 1.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.0 | 2017.98 | 0.0 | 1.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.0 | 79.75 | 0.0 | 1.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.0 | 2070.62 | 0.0 | 1.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.0 | 27.5 | 0.0 | 1.0 |
| 总分 |  | 5.0 |  | 0.0 | 5.0 |

### netperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.0 | 390.53 | 0.0 | 1.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.0 | 2017.98 | 0.0 | 1.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.0 | 79.75 | 0.0 | 1.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.0 | 2070.62 | 0.0 | 1.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.0 | 27.5 | 0.0 | 1.0 |
| 总分 |  | 5.0 |  | 0.0 | 5.0 |
