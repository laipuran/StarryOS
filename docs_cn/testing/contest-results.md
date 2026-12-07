# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

- 队伍：又是内核（武汉大学；队伍编号：T2026104869912836）。
- 来源：[希冀平台初赛评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn)，赛事：[2026 年全国大学生计算机系统能力大赛-操作系统设计赛-中西部与华南区域赛-内核实现赛道](https://os.educg.com)。
- 最新评测状态：Accpted / 评测完成；最后提交时间：2026-12-07 15:04:20；评测开始：2026-12-07 15:50:55.084572+08:00；结束：2026-12-07 17:54:59.129074+08:00；总分：1007.8106119792574。
- 版本范围：评测页未显示本次提交对应的源码提交号，源码版本尚未核实。以下汇总和样例明细按该次评测页原值记录。

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 92 | 92 | 92 | 88 | 364 |
| busybox | 54 | 40 | 54 | 54 | 202 |
| cyclictest | 4.0 | 0.0 | 0.0 | 0.0 | 4.0 |
| iozone | 20.0 | 0.0 | 20.0 | 0.0 | 40.0 |
| iperf | 6.0 | 0.0 | 6.0 | 0.0 | 12.0 |
| libcbench | 30.87040271070585 | 0.0 | 28.981176491355175 | 0.0 | 59.851579202061025 |
| libctest | - | - | 215 | 0 | 215 |
| lmbench | 41.578751031515786 | 0.0 | 41.380281745680485 | 0.0 | 82.95903277719627 |
| ltp | 0 | 0 | 0 | 0 | 0 |
| lua | 9 | 0 | 9 | 0 | 18 |
| netperf | 5.0 | 0.0 | 5.0 | 0.0 | 10.0 |
| 总分 | 262.44915374222165 | 132.0 | 471.36145823703566 | 142.0 | 1007.8106119792574 |

## 测试样例明细

- 按评测页逐项记录 608 条测试样例得分，覆盖页面提供的 21 个明细分项表。
- 页面未提供 glibc libctest 明细表；ltp-glibc 和 ltp-musl 页面仅显示总分行，没有逐样例明细。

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
| test_yield | 0 | 4 | 0 | 4 | 4 | 4 | 4 |
| 总分 |  |  | 88 |  |  | 92 | 180 |

### busybox-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| busybox [ -f test.txt ] | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox ash -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox basename /aaa/bbb | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cal | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cat test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox clear | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox cp busybox_cmd.txt busybox_cmd.bak | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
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
| busybox find -name "busybox_cmd.txt" | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox free | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox grep hello busybox_cmd.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox head test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hexdump -C test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox hwclock | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox kill 10 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| busybox ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox md5sum test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox mkdir test_dir | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox more test.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox mv test_dir test | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox od test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox printf "abcn" | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox ps | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox pwd | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox rm busybox_cmd.bak | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox rm test.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox rmdir test | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox sh -c 'sleep 5' & ./busybox kill $! | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sh -c exit | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sleep 1 | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox sort test.txt \| ./busybox uniq | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox stat test.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox strings test.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox tail test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox touch test.txt | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox true | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uname | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox uptime | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| busybox wc test.txt | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| busybox which ls | 1 | 1 | 1 | 1 | 1 | 1 | 2 |
| 总分 |  |  | 40 |  |  | 54 | 94 |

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
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 0.0 | 1862.0 | 1.0 | 1.0 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 0.0 | 1558.125 | 1.0 | 1.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 0.0 | 1310.0 | 1.0 | 1.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 0.0 | 13842.75 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 4.0 | 4.0 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 0.0 | 1862.0 | 0.0 | 0.0 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 0.0 | 1558.125 | 0.0 | 0.0 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 0.0 | 1310.0 | 0.0 | 0.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 0.0 | 13842.75 | 0.0 | 0.0 |
| 总分 |  | 0.0 |  | 0.0 | 0.0 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 0 | 7123.18 | 0.0 | 623.8 | 7123.18 | 1.0 | 1.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 0 | 3204.25 | 0.0 | 304.28 | 3204.25 | 1.0 | 1.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 0 | 14183.61 | 0.0 | 1594.04 | 14183.61 | 1.0 | 1.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 0 | 3724.0 | 0.0 | 224.46 | 3724.0 | 1.0 | 1.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 0 | 3609.25 | 0.0 | 354.41 | 3609.25 | 1.0 | 1.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 0 | 8305.9 | 0.0 | 784.12 | 8305.9 | 1.0 | 1.0 |
| iozone random-read 4 initial writers (kb/sec) | 0 | 3401.72 | 0.0 | 155.87 | 3401.72 | 1.0 | 1.0 |
| iozone random-read 4 random readers (kb/sec) | 0 | 11082.03 | 0.0 | 508.86 | 11082.03 | 1.0 | 1.0 |
| iozone random-read 4 random writers (kb/sec) | 0 | 7140.81 | 0.0 | 197.91 | 7140.81 | 1.0 | 1.0 |
| iozone random-read 4 rewriters (kb/sec) | 0 | 7196.32 | 0.0 | 586.82 | 7196.32 | 1.0 | 1.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 0 | 3331.39 | 0.0 | 226.56 | 3331.39 | 1.0 | 1.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 0 | 10743.42 | 0.0 | 900.72 | 10743.42 | 1.0 | 1.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 0 | 4906.05 | 0.0 | 904.28 | 4906.05 | 1.0 | 1.0 |
| iozone stride-read 4 initial writers (kb/sec) | 0 | 3468.09 | 0.0 | 140.12 | 3468.09 | 1.0 | 1.0 |
| iozone stride-read 4 rewriters (kb/sec) | 0 | 7004.64 | 0.0 | 395.21 | 7004.64 | 1.0 | 1.0 |
| iozone stride-read 4 stride readers (kb/sec) | 0 | 11848.11 | 0.0 | 976.79 | 11848.11 | 1.0 | 1.0 |
| iozone write/read 4 initial writers (kb/sec) | 0 | 3524.04 | 0.0 | 372.33 | 3524.04 | 1.0 | 1.0 |
| iozone write/read 4 re-readers (kb/sec) | 0 | 13064.75 | 0.0 | 366.52 | 13064.75 | 1.0 | 1.0 |
| iozone write/read 4 readers (kb/sec) | 0 | 13135.64 | 0.0 | 1383.33 | 13135.64 | 1.0 | 1.0 |
| iozone write/read 4 rewriters (kb/sec) | 0 | 7471.07 | 0.0 | 1011.68 | 7471.07 | 1.0 | 1.0 |
| 总分 |  |  | 0.0 |  |  | 20.0 | 20.0 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 0 | 7123.18 | 0.0 | 1274.68 | 7123.18 | 1.0 | 1.0 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 0 | 3204.25 | 0.0 | 410.01 | 3204.25 | 1.0 | 1.0 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 0 | 14183.61 | 0.0 | 1787.59 | 14183.61 | 1.0 | 1.0 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 0 | 3724.0 | 0.0 | 337.45 | 3724.0 | 1.0 | 1.0 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 0 | 3609.25 | 0.0 | 301.82 | 3609.25 | 1.0 | 1.0 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 0 | 8305.9 | 0.0 | 443.07 | 8305.9 | 1.0 | 1.0 |
| iozone random-read 4 initial writers (kb/sec) | 0 | 3401.72 | 0.0 | 322.91 | 3401.72 | 1.0 | 1.0 |
| iozone random-read 4 random readers (kb/sec) | 0 | 11082.03 | 0.0 | 351.91 | 11082.03 | 1.0 | 1.0 |
| iozone random-read 4 random writers (kb/sec) | 0 | 7140.81 | 0.0 | 259.98 | 7140.81 | 1.0 | 1.0 |
| iozone random-read 4 rewriters (kb/sec) | 0 | 7196.32 | 0.0 | 661.8 | 7196.32 | 1.0 | 1.0 |
| iozone read-backwards 4 initial writers (kb/sec) | 0 | 3331.39 | 0.0 | 261.06 | 3331.39 | 1.0 | 1.0 |
| iozone read-backwards 4 reverse readers (kb/sec) | 0 | 10743.42 | 0.0 | 983.1 | 10743.42 | 1.0 | 1.0 |
| iozone read-backwards 4 rewriters (kb/sec) | 0 | 4906.05 | 0.0 | 767.83 | 4906.05 | 1.0 | 1.0 |
| iozone stride-read 4 initial writers (kb/sec) | 0 | 3468.09 | 0.0 | 387.26 | 3468.09 | 1.0 | 1.0 |
| iozone stride-read 4 rewriters (kb/sec) | 0 | 7004.64 | 0.0 | 1153.61 | 7004.64 | 1.0 | 1.0 |
| iozone stride-read 4 stride readers (kb/sec) | 0 | 11848.11 | 0.0 | 1175.34 | 11848.11 | 1.0 | 1.0 |
| iozone write/read 4 initial writers (kb/sec) | 0 | 3524.04 | 0.0 | 269.12 | 3524.04 | 1.0 | 1.0 |
| iozone write/read 4 re-readers (kb/sec) | 0 | 13064.75 | 0.0 | 938.78 | 13064.75 | 1.0 | 1.0 |
| iozone write/read 4 readers (kb/sec) | 0 | 13135.64 | 0.0 | 819.56 | 13135.64 | 1.0 | 1.0 |
| iozone write/read 4 rewriters (kb/sec) | 0 | 7471.07 | 0.0 | 1098.99 | 7471.07 | 1.0 | 1.0 |
| 总分 |  |  | 0.0 |  |  | 20.0 | 20.0 |

### iperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 0.0 | 796.0 | 1.0 | 1.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 0.0 | 393.0 | 1.0 | 1.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 0.0 | 1310.72 | 1.0 | 1.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 0.0 | 442.0 | 1.0 | 1.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 0.0 | 792.0 | 1.0 | 1.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 0.0 | 381.0 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 6.0 | 6.0 |

### iperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| iperf BASIC_TCP (Mbits/sec) | 796.0 | 0.0 | 796.0 | 1.0 | 1.0 |
| iperf BASIC_UDP (Mbits/sec) | 393.0 | 0.0 | 393.0 | 1.0 | 1.0 |
| iperf PARALLEL_TCP (Mbits/sec) | 1310.72 | 0.0 | 1310.72 | 1.0 | 1.0 |
| iperf PARALLEL_UDP (Mbits/sec) | 442.0 | 0.0 | 442.0 | 1.0 | 1.0 |
| iperf REVERSE_TCP (Mbits/sec) | 792.0 | 0.0 | 792.0 | 1.0 | 1.0 |
| iperf REVERSE_UDP (Mbits/sec) | 381.0 | 0.0 | 381.0 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 6.0 | 6.0 |

### libcbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 0.0 | 0.118578071 | 1.0 | 1.0 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 0.0 | 0.107088632 | 1.0 | 1.0 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 0.0 | 0.36015349 | 1.0 | 1.0 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 0.0 | 0.384919462 | 1.0 | 1.0 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 0.0 | 0.096989785 | 1.0 | 1.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 0.0 | 0.09632549 | 1.0 | 1.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 0.0 | 0.014186324 | 1.0 | 1.0 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 0.0 | 0.010810043 | 1.0 | 1.0 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 0.0 | 0.892420718 | 1.9339295258270774 | 1.9339295258270774 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 0.0 | 1.284791557 | 1.9809306732547278 | 1.9809306732547278 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 0.0 | 1.006433722 | 1.0 | 1.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 0.0 | 0.080551368 | 1.0 | 1.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 0.0 | 0.088259223 | 1.0728393337430582 | 1.0728393337430582 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 0.0 | 0.083251251 | 1.22600166092399 | 1.22600166092399 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 0.0 | 0.286712251 | 1.0 | 1.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 0.0 | 0.767822967 | 1.0882815960361862 | 1.0882815960361862 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 0.0 | 0.765147171 | 1.241256581735437 | 1.241256581735437 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 0.0 | 0.025313365 | 1.0 | 1.0 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 0.0 | 0.012811332 | 1.0 | 1.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 0.0 | 0.013459429 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 0.0 | 0.013963025 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 0.0 | 0.011749838 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 0.0 | 0.011944437 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 0.0 | 0.011402239 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 0.0 | 0.020868089 | 1.0 | 1.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 0.0 | 0.036977802 | 1.6157010630323565 | 1.6157010630323565 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 0.0 | 0.109599811 | 1.7114622761530127 | 1.7114622761530127 |
| 总分 |  | 0.0 |  | 30.87040271070585 | 30.87040271070585 |

### libcbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 0.0 | 0.118578071 | 1.0 | 1.0 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 0.0 | 0.107088632 | 1.0 | 1.0 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 0.0 | 0.36015349 | 1.0 | 1.0 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 0.0 | 0.384919462 | 1.0 | 1.0 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 0.0 | 0.096989785 | 1.0 | 1.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 0.0 | 0.09632549 | 1.0 | 1.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 0.0 | 0.014186324 | 1.0 | 1.0 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 0.0 | 0.010810043 | 1.0 | 1.0 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 0.0 | 0.892420718 | 1.9850745284916167 | 1.9850745284916167 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 0.0 | 1.284791557 | 1.9827882352748059 | 1.9827882352748059 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 0.0 | 1.006433722 | 1.0 | 1.0 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 0.0 | 0.080551368 | 1.0 | 1.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 0.0 | 0.088259223 | 1.0 | 1.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 0.0 | 0.083251251 | 1.0 | 1.0 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 0.0 | 0.286712251 | 1.0 | 1.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 0.0 | 0.767822967 | 1.0 | 1.0 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 0.0 | 0.765147171 | 1.0133137275887543 | 1.0133137275887543 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 0.0 | 0.025313365 | 1.0 | 1.0 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 0.0 | 0.012811332 | 1.0 | 1.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 0.0 | 0.013459429 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 0.0 | 0.013963025 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 0.0 | 0.011749838 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 0.0 | 0.011944437 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 0.0 | 0.011402239 | 1.0 | 1.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 0.0 | 0.020868089 | 1.0 | 1.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 0.0 | 0.036977802 | 1.0 | 1.0 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 0.0 | 0.109599811 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 28.981176491355175 | 28.981176491355175 |

### libctest-musl

| 测试点 | rv / pass | rv / score | la / pass | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libctest dynamic argv | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic basename | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic clocale_mbfuncs | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic clock_gettime | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic crypt | 0 | 0 | 0 | 0 | 0 |
| libctest dynamic daemon_failure | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic dirname | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic dlopen | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic dn_expand_empty | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic dn_expand_ptr_0 | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic env | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fdopen | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fflush_exit | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fgets_eof | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fgetwc_buffering | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fnmatch | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fpclassify_invalid_ld80 | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fscanf | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic ftello_unflushed_append | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic fwscanf | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic getpwnam_r_crash | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic getpwnam_r_errno | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic iconv_open | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic iconv_roundtrips | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic inet_ntop_v4mapped | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic inet_pton | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic inet_pton_empty_last_field | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic iswspace_null | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic lrand48_signextend | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic lseek_large | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic malloc_0 | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic mbc | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic mbsrtowcs_overflow | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic memmem_oob | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic memmem_oob_read | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic memstream | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic mkdtemp_failure | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic mkstemp_failure | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic printf_1e9_oob | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic printf_fmt_g_round | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic printf_fmt_g_zeros | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic printf_fmt_n | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_cancel | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_cancel_points | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_cond | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_cond_smasher | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_condattr_setclock | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_exit_cancel | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_once_deadlock | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_robust_detach | 0 | 0 | 0 | 0 | 0 |
| libctest dynamic pthread_rwlock_ebusy | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic pthread_tsd | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic putenv_doublefree | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic qsort | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic random | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regex_backref_0 | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regex_bracket_icase | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regex_ere_backref | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regex_escaped_high_byte | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regex_negated_range | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic regexec_nosub | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic rewind_clear_error | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic rlimit_open_files | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic scanf_bytes_consumed | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic scanf_match_literal_eof | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic scanf_nullbyte_char | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic search_hsearch | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic search_insque | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic search_lsearch | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic search_tsearch | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic sem_init | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic setjmp | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic setvbuf_unget | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic sigprocmask_internal | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic snprintf | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic socket | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic sscanf | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic sscanf_eof | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic sscanf_long | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic stat | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic statvfs | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strftime | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_memcpy | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_memmem | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_memset | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_strchr | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_strcspn | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic string_strstr | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strptime | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strtod | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strtod_simple | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strtof | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strtol | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strtold | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic strverscmp | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic swprintf | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic syscall_sign_extend | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic tgmath | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic time | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic tls_get_new_dtv | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic tls_init | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic tls_local_exec | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic udiv | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic ungetc | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic uselocale_0 | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic utime | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic wcsncpy_read_overflow | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic wcsstr | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic wcsstr_false_negative | 0 | 0 | 1 | 1 | 1 |
| libctest dynamic wcstol | 0 | 0 | 1 | 1 | 1 |
| libctest static argv | 0 | 0 | 1 | 1 | 1 |
| libctest static basename | 0 | 0 | 1 | 1 | 1 |
| libctest static clocale_mbfuncs | 0 | 0 | 1 | 1 | 1 |
| libctest static clock_gettime | 0 | 0 | 1 | 1 | 1 |
| libctest static crypt | 0 | 0 | 0 | 0 | 0 |
| libctest static daemon_failure | 0 | 0 | 1 | 1 | 1 |
| libctest static dirname | 0 | 0 | 1 | 1 | 1 |
| libctest static dn_expand_empty | 0 | 0 | 1 | 1 | 1 |
| libctest static dn_expand_ptr_0 | 0 | 0 | 1 | 1 | 1 |
| libctest static env | 0 | 0 | 1 | 1 | 1 |
| libctest static fdopen | 0 | 0 | 1 | 1 | 1 |
| libctest static fflush_exit | 0 | 0 | 1 | 1 | 1 |
| libctest static fgets_eof | 0 | 0 | 1 | 1 | 1 |
| libctest static fgetwc_buffering | 0 | 0 | 1 | 1 | 1 |
| libctest static fnmatch | 0 | 0 | 1 | 1 | 1 |
| libctest static fpclassify_invalid_ld80 | 0 | 0 | 1 | 1 | 1 |
| libctest static fscanf | 0 | 0 | 1 | 1 | 1 |
| libctest static ftello_unflushed_append | 0 | 0 | 1 | 1 | 1 |
| libctest static fwscanf | 0 | 0 | 1 | 1 | 1 |
| libctest static getpwnam_r_crash | 0 | 0 | 1 | 1 | 1 |
| libctest static getpwnam_r_errno | 0 | 0 | 1 | 1 | 1 |
| libctest static iconv_open | 0 | 0 | 1 | 1 | 1 |
| libctest static iconv_roundtrips | 0 | 0 | 1 | 1 | 1 |
| libctest static inet_ntop_v4mapped | 0 | 0 | 1 | 1 | 1 |
| libctest static inet_pton | 0 | 0 | 1 | 1 | 1 |
| libctest static inet_pton_empty_last_field | 0 | 0 | 1 | 1 | 1 |
| libctest static iswspace_null | 0 | 0 | 1 | 1 | 1 |
| libctest static lrand48_signextend | 0 | 0 | 1 | 1 | 1 |
| libctest static lseek_large | 0 | 0 | 1 | 1 | 1 |
| libctest static malloc_0 | 0 | 0 | 1 | 1 | 1 |
| libctest static mbc | 0 | 0 | 1 | 1 | 1 |
| libctest static mbsrtowcs_overflow | 0 | 0 | 1 | 1 | 1 |
| libctest static memmem_oob | 0 | 0 | 1 | 1 | 1 |
| libctest static memmem_oob_read | 0 | 0 | 1 | 1 | 1 |
| libctest static memstream | 0 | 0 | 1 | 1 | 1 |
| libctest static mkdtemp_failure | 0 | 0 | 1 | 1 | 1 |
| libctest static mkstemp_failure | 0 | 0 | 1 | 1 | 1 |
| libctest static pleval | 0 | 0 | 0 | 0 | 0 |
| libctest static printf_1e9_oob | 0 | 0 | 1 | 1 | 1 |
| libctest static printf_fmt_g_round | 0 | 0 | 1 | 1 | 1 |
| libctest static printf_fmt_g_zeros | 0 | 0 | 1 | 1 | 1 |
| libctest static printf_fmt_n | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_cancel | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_cancel_points | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_cancel_sem_wait | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_cond | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_cond_smasher | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_condattr_setclock | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_exit_cancel | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_once_deadlock | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_robust_detach | 0 | 0 | 0 | 0 | 0 |
| libctest static pthread_rwlock_ebusy | 0 | 0 | 1 | 1 | 1 |
| libctest static pthread_tsd | 0 | 0 | 1 | 1 | 1 |
| libctest static putenv_doublefree | 0 | 0 | 1 | 1 | 1 |
| libctest static qsort | 0 | 0 | 1 | 1 | 1 |
| libctest static random | 0 | 0 | 1 | 1 | 1 |
| libctest static regex_backref_0 | 0 | 0 | 1 | 1 | 1 |
| libctest static regex_bracket_icase | 0 | 0 | 1 | 1 | 1 |
| libctest static regex_ere_backref | 0 | 0 | 1 | 1 | 1 |
| libctest static regex_escaped_high_byte | 0 | 0 | 1 | 1 | 1 |
| libctest static regex_negated_range | 0 | 0 | 1 | 1 | 1 |
| libctest static regexec_nosub | 0 | 0 | 1 | 1 | 1 |
| libctest static rewind_clear_error | 0 | 0 | 1 | 1 | 1 |
| libctest static rlimit_open_files | 0 | 0 | 1 | 1 | 1 |
| libctest static scanf_bytes_consumed | 0 | 0 | 1 | 1 | 1 |
| libctest static scanf_match_literal_eof | 0 | 0 | 1 | 1 | 1 |
| libctest static scanf_nullbyte_char | 0 | 0 | 1 | 1 | 1 |
| libctest static search_hsearch | 0 | 0 | 1 | 1 | 1 |
| libctest static search_insque | 0 | 0 | 1 | 1 | 1 |
| libctest static search_lsearch | 0 | 0 | 1 | 1 | 1 |
| libctest static search_tsearch | 0 | 0 | 1 | 1 | 1 |
| libctest static setjmp | 0 | 0 | 1 | 1 | 1 |
| libctest static setvbuf_unget | 0 | 0 | 1 | 1 | 1 |
| libctest static sigprocmask_internal | 0 | 0 | 1 | 1 | 1 |
| libctest static snprintf | 0 | 0 | 1 | 1 | 1 |
| libctest static socket | 0 | 0 | 1 | 1 | 1 |
| libctest static sscanf | 0 | 0 | 1 | 1 | 1 |
| libctest static sscanf_eof | 0 | 0 | 1 | 1 | 1 |
| libctest static sscanf_long | 0 | 0 | 1 | 1 | 1 |
| libctest static stat | 0 | 0 | 1 | 1 | 1 |
| libctest static statvfs | 0 | 0 | 1 | 1 | 1 |
| libctest static strftime | 0 | 0 | 1 | 1 | 1 |
| libctest static string | 0 | 0 | 1 | 1 | 1 |
| libctest static string_memcpy | 0 | 0 | 1 | 1 | 1 |
| libctest static string_memmem | 0 | 0 | 1 | 1 | 1 |
| libctest static string_memset | 0 | 0 | 1 | 1 | 1 |
| libctest static string_strchr | 0 | 0 | 1 | 1 | 1 |
| libctest static string_strcspn | 0 | 0 | 1 | 1 | 1 |
| libctest static string_strstr | 0 | 0 | 1 | 1 | 1 |
| libctest static strptime | 0 | 0 | 1 | 1 | 1 |
| libctest static strtod | 0 | 0 | 1 | 1 | 1 |
| libctest static strtod_simple | 0 | 0 | 1 | 1 | 1 |
| libctest static strtof | 0 | 0 | 1 | 1 | 1 |
| libctest static strtol | 0 | 0 | 1 | 1 | 1 |
| libctest static strtold | 0 | 0 | 1 | 1 | 1 |
| libctest static strverscmp | 0 | 0 | 1 | 1 | 1 |
| libctest static swprintf | 0 | 0 | 1 | 1 | 1 |
| libctest static syscall_sign_extend | 0 | 0 | 1 | 1 | 1 |
| libctest static tgmath | 0 | 0 | 1 | 1 | 1 |
| libctest static time | 0 | 0 | 1 | 1 | 1 |
| libctest static tls_align | 0 | 0 | 1 | 1 | 1 |
| libctest static udiv | 0 | 0 | 1 | 1 | 1 |
| libctest static ungetc | 0 | 0 | 1 | 1 | 1 |
| libctest static uselocale_0 | 0 | 0 | 1 | 1 | 1 |
| libctest static utime | 0 | 0 | 1 | 1 | 1 |
| libctest static wcsncpy_read_overflow | 0 | 0 | 1 | 1 | 1 |
| libctest static wcsstr | 0 | 0 | 1 | 1 | 1 |
| libctest static wcsstr_false_negative | 0 | 0 | 1 | 1 | 1 |
| libctest static wcstol | 0 | 0 | 1 | 1 | 1 |
| 总分 |  | 0 |  | 215 | 215 |

### lmbench-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 0.0 | 978.2374643 | 1.5199921111833459 | 1.5199921111833459 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 0.0 | 127.244 | 1.0 | 1.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 0.0 | 141.9106 | 1.0 | 1.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 0.0 | 920010.2 | 1.2161228212469817 | 1.2161228212469817 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 0.0 | 2004.3333 | 1.0 | 1.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 0.0 | 4409.188 | 1.0 | 1.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 0.0 | 56.05561 | 1.0 | 1.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 0.0 | 18.84948 | 1.3800041168244428 | 1.3800041168244428 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 0.0 | 25.89064 | 1.0 | 1.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 0.0 | 29.54674 | 1.0 | 1.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 0.0 | 501.2352 | 1.700090296930463 | 1.700090296930463 |
| lmbench Simple read:(microseconds) | 16.8192 | 0.0 | 16.8192 | 1.0458464136225265 | 1.0458464136225265 |
| lmbench Simple stat:(microseconds) | 425.2565 | 0.0 | 425.2565 | 1.7026773253318879 | 1.7026773253318879 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 0.0 | 9.25013 | 1.360452231482152 | 1.360452231482152 |
| lmbench Simple write:(microseconds) | 16.87553 | 0.0 | 16.87553 | 1.0950921245140153 | 1.0950921245140153 |
| lmbench bw_file_rd io_only | 71703.7 | 0.0 | 71703.7 | 1.0 | 1.0 |
| lmbench bw_file_rd open2close | 2637.494 | 0.0 | 2637.494 | 1.0 | 1.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 0.0 | 1037.403 | 1.0 | 1.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 0.0 | 187.0208 | 1.0 | 1.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 0.0 | 40.77077 | 1.0 | 1.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 0.0 | 43.86385 | 1.0 | 1.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 0.0 | 41.24 | 1.0 | 1.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 0.0 | 47.74923 | 1.0 | 1.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 0.0 | 41.58071 | 1.0 | 1.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 0.0 | 8703.026 | 1.94872013481288 | 1.94872013481288 |
| lmbench context switch 8:(microseconds) | 41.04231 | 0.0 | 41.04231 | 1.0 | 1.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 0.0 | 2952.14 | 1.8112623385069815 | 1.8112623385069815 |
| lmbench fs latency 0k create | 24573 | 0.0 | 24573 | 1.0 | 1.0 |
| lmbench fs latency 0k remove | 30703 | 0.0 | 30703 | 1.0 | 1.0 |
| lmbench fs latency 10k create | 11723 | 0.0 | 11723 | 1.0 | 1.0 |
| lmbench fs latency 10k remove | 23688 | 0.0 | 23688 | 1.0 | 1.0 |
| lmbench fs latency 1k create | 15130 | 0.0 | 15130 | 1.0 | 1.0 |
| lmbench fs latency 1k remove | 255558 | 0.0 | 255558 | 1.0 | 1.0 |
| lmbench fs latency 4k create | 13265 | 0.0 | 13265 | 1.0 | 1.0 |
| lmbench fs latency 4k remove | 126595 | 0.0 | 126595 | 1.0 | 1.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 0.0 | 4109.0 | 1.7984911170601119 | 1.7984911170601119 |
| 总分 |  | 0.0 |  | 41.578751031515786 | 41.578751031515786 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 0.0 | 978.2374643 | 1.5318147007099858 | 1.5318147007099858 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 0.0 | 127.244 | 1.0 | 1.0 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 0.0 | 141.9106 | 1.0 | 1.0 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 0.0 | 920010.2 | 1.3654410932617922 | 1.3654410932617922 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 0.0 | 2004.3333 | 1.0 | 1.0 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 0.0 | 4409.188 | 1.0 | 1.0 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 0.0 | 56.05561 | 1.0 | 1.0 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 0.0 | 18.84948 | 1.0 | 1.0 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 0.0 | 25.89064 | 1.0 | 1.0 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 0.0 | 29.54674 | 1.0 | 1.0 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 0.0 | 501.2352 | 1.6459600203656886 | 1.6459600203656886 |
| lmbench Simple read:(microseconds) | 16.8192 | 0.0 | 16.8192 | 1.0860088470319633 | 1.0860088470319633 |
| lmbench Simple stat:(microseconds) | 425.2565 | 0.0 | 425.2565 | 1.8554347787746925 | 1.8554347787746925 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 0.0 | 9.25013 | 1.2281081455071443 | 1.2281081455071443 |
| lmbench Simple write:(microseconds) | 16.87553 | 0.0 | 16.87553 | 1.2268983551923998 | 1.2268983551923998 |
| lmbench bw_file_rd io_only | 71703.7 | 0.0 | 71703.7 | 1.0 | 1.0 |
| lmbench bw_file_rd open2close | 2637.494 | 0.0 | 2637.494 | 1.0 | 1.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 0.0 | 1037.403 | 1.0 | 1.0 |
| lmbench bw_mmap_rd open2close | 187.0208 | 0.0 | 187.0208 | 1.0 | 1.0 |
| lmbench context switch 16:(microseconds) | 40.77077 | 0.0 | 40.77077 | 1.0 | 1.0 |
| lmbench context switch 24:(microseconds) | 43.86385 | 0.0 | 43.86385 | 1.0 | 1.0 |
| lmbench context switch 2:(microseconds) | 41.24 | 0.0 | 41.24 | 1.0 | 1.0 |
| lmbench context switch 32:(microseconds) | 47.74923 | 0.0 | 47.74923 | 1.0 | 1.0 |
| lmbench context switch 4:(microseconds) | 41.58071 | 0.0 | 41.58071 | 1.0 | 1.0 |
| lmbench context switch 64:(microseconds) | 8703.026 | 0.0 | 8703.026 | 1.9367346483855155 | 1.9367346483855155 |
| lmbench context switch 8:(microseconds) | 41.04231 | 0.0 | 41.04231 | 1.0 | 1.0 |
| lmbench context switch 96:(microseconds) | 2952.14 | 0.0 | 2952.14 | 1.7968964886489123 | 1.7968964886489123 |
| lmbench fs latency 0k create | 24573 | 0.0 | 24573 | 1.0 | 1.0 |
| lmbench fs latency 0k remove | 30703 | 0.0 | 30703 | 1.0 | 1.0 |
| lmbench fs latency 10k create | 11723 | 0.0 | 11723 | 1.0 | 1.0 |
| lmbench fs latency 10k remove | 23688 | 0.0 | 23688 | 1.0 | 1.0 |
| lmbench fs latency 1k create | 15130 | 0.0 | 15130 | 1.0 | 1.0 |
| lmbench fs latency 1k remove | 255558 | 0.0 | 255558 | 1.0 | 1.0 |
| lmbench fs latency 4k create | 13265 | 0.0 | 13265 | 1.0 | 1.0 |
| lmbench fs latency 4k remove | 126595 | 0.0 | 126595 | 1.0 | 1.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 0.0 | 4109.0 | 1.706984667802385 | 1.706984667802385 |
| 总分 |  | 0.0 |  | 41.380281745680485 | 41.380281745680485 |

### ltp-glibc

页面未提供逐测试样例明细；总分行原值：总分 | 0。

### ltp-musl

页面未提供逐测试样例明细；总分行原值：总分 | 0。

### lua-glibc

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua file_io.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua max_min.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua random.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua remove.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua round_num.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua sin30.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua sort.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua strings.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| 总分 |  |  | 0 |  |  | 9 | 9 |

### lua-musl

| 测试点 | rv / pass | rv / all | rv / score | la / pass | la / all | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lua date.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua file_io.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua max_min.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua random.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua remove.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua round_num.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua sin30.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua sort.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| lua strings.lua | 0 | 1 | 0 | 1 | 1 | 1 | 1 |
| 总分 |  |  | 0 |  |  | 9 | 9 |

### netperf-glibc

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 0.0 | 390.53 | 1.0 | 1.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 0.0 | 2017.98 | 1.0 | 1.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 0.0 | 79.75 | 1.0 | 1.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 0.0 | 2070.62 | 1.0 | 1.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 0.0 | 27.5 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 5.0 | 5.0 |

### netperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 0.0 | 390.53 | 1.0 | 1.0 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 0.0 | 2017.98 | 1.0 | 1.0 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 0.0 | 79.75 | 1.0 | 1.0 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 0.0 | 2070.62 | 1.0 | 1.0 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 0.0 | 27.5 | 1.0 | 1.0 |
| 总分 |  | 0.0 |  | 5.0 | 5.0 |
