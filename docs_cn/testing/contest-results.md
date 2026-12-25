# 2026 年操作系统设计赛中西部与华南区域赛（内核实现赛道）初赛评测结果

## 评测信息

| 项目 | 结果 |
| --- | --- |
| 队伍 | 又是内核（武汉大学；T2026104869912836） |
| 提交时间 | 2026-12-24 14:57:53 |
| 评测状态 | Accpted / 评测完成 |
| 评测开始 | 2026-12-24 14:58:50.733514+08:00 |
| 评测结束 | 2026-12-24 16:14:17.610368+08:00 |
| 源码版本 | 本次提测基线为 `627edcccfabde9d81852949e3201145f5291d511`，平台未显示提交哈希。 |
| 内核版本 | 实际加载的 ELF 哈希未核实 |
| LTP 覆盖 | RV、LA 串口均显示竞赛清单请求 792 项。两份日志均在 `ltp-musl` 达到 1 MB 上限被截断，RV 截至第 527 项 `poll02`，LA 截至第 540 项 `proc01`。后续结果以平台评分为准。 |
| LTP 明细 | 两架构的 musl、glibc 各有 788 项评分。平台均未列出清单中的 `data_space`、`ftest02`、`set_robust_list01` 和 `stack_space`。`-` 表示平台未列出该项结果，不计作零分。 |
| 总分口径 | 总分按平台公布值记录，与分项之和不同。 |
| 来源 | [希冀平台评测页](https://course.educg.net//pages/contest/contest_submit.jsp?contestID=z0ZUSt-KKQQ&my=false&contestCID=0#contestSubAn) |

## 得分汇总

| 测试点 | glibc-la | glibc-rv | musl-la | musl-rv | 总分 |
| --- | --- | --- | --- | --- | --- |
| basic | 102 | 102 | 102 | 102 | 408 |
| busybox | 54 | 54 | 54 | 54 | 216 |
| cyclictest | 5.986680514247627 | 5.98966218192895 | 0.0 | 5.99068058663075 | 17.967023282807325 |
| iozone | 39.138092508487084 | 39.13269632052901 | 38.660638550547546 | 38.9045635633659 | 155.83599094292953 |
| iperf | 6.0 | 6.0 | 6.0 | 6.0 | 24.0 |
| libcbench | 37.5321021393542 | 36.39607508194182 | 34.859866162912695 | 31.989513769751117 | 140.77755715395983 |
| libctest | - | - | 215 | 215 | 430 |
| lmbench | 58.55624767028947 | 59.12349516854456 | 59.100866433511015 | 59.20312399338091 | 235.98373326572596 |
| ltp | 5222 | 5222 | 5226 | 5222 | 20892 |
| lua | 9 | 9 | 9 | 9 | 36 |
| netperf | 8.534906223057304 | 8.550440976425746 | 8.723411589750846 | 8.618412864388095 | 34.42717165362199 |
| 总分 | 5542.748029055436 | 5542.19236972937 | 5753.344782736722 | 5752.706294777517 | 2698.9914762990443 |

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
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.9962406015037595 | 1862.0 | 1.9930182599355533 | 3.9892588614393127 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.9934215804251905 | 1558.125 | 1.993662254312074 | 3.9870838347372644 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 1.0 | 2.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 1.0 | 2.0 |
| 总分 |  | 5.98966218192895 |  | 5.986680514247627 | 11.976342696176577 |

### cyclictest-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| cyclictest NO_STRESS_P1 (microseconds) | 1862.0 | 1.9967776584317938 | 1862.0 | 0.0 | 1.9967776584317938 |
| cyclictest NO_STRESS_P8 (microseconds) | 1558.125 | 1.993902928198957 | 1558.125 | 0.0 | 1.993902928198957 |
| cyclictest STRESS_P1 (microseconds) | 1310.0 | 1.0 | 1310.0 | 0.0 | 1.0 |
| cyclictest STRESS_P8 (microseconds) | 13842.75 | 1.0 | 13842.75 | 0.0 | 1.0 |
| 总分 |  | 5.99068058663075 |  | 0.0 | 5.99068058663075 |

### iozone-glibc

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 179647.06 | 7123.18 | 1.9603490310389717 | 179963.22 | 7123.18 | 1.960418689996767 | 3.920767721035739 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 85268.69 | 3204.25 | 1.9624217283037888 | 114219.34 | 3204.25 | 1.971946519740002 | 3.934368248043791 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 233631.81 | 14183.61 | 1.9392907583945869 | 226249.66 | 14183.61 | 1.937309916841422 | 3.876600675236009 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 125335.35 | 3724.0 | 1.9702877121259086 | 124467.26 | 3724.0 | 1.9700804854224316 | 3.9403681975483402 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 125152.74 | 3609.25 | 1.9711612386592574 | 125415.87 | 3609.25 | 1.9712217441062283 | 3.9423829827654857 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 214943.89 | 8305.9 | 1.9613578222670112 | 212224.94 | 8305.9 | 1.9608627525115567 | 3.922220574778568 |
| iozone random-read 4 initial writers (kb/sec) | 125138.16 | 3401.72 | 1.9728162856158344 | 125412.2 | 3401.72 | 1.9728756851406801 | 3.9456919707565143 |
| iozone random-read 4 random readers (kb/sec) | 140572.72 | 11082.03 | 1.9211651449868794 | 137136.33 | 11082.03 | 1.9191896851840793 | 3.8403548301709587 |
| iozone random-read 4 random writers (kb/sec) | 121012.93 | 7140.81 | 1.9409913469577176 | 119961.76 | 7140.81 | 1.9404742811375892 | 3.881465628095307 |
| iozone random-read 4 rewriters (kb/sec) | 214954.66 | 7196.32 | 1.9665216841542306 | 212235.42 | 7196.32 | 1.9660927473840135 | 3.9326144315382443 |
| iozone read-backwards 4 initial writers (kb/sec) | 125152.74 | 3331.39 | 1.9733814057926338 | 125412.2 | 3331.39 | 1.9734364758771474 | 3.946817881669781 |
| iozone read-backwards 4 reverse readers (kb/sec) | 141166.77 | 10743.42 | 1.923895545672682 | 135898.23 | 10743.42 | 1.920945107232081 | 3.8448406529047627 |
| iozone read-backwards 4 rewriters (kb/sec) | 214943.89 | 4906.05 | 1.977175206050286 | 212224.94 | 4906.05 | 1.976882782956612 | 3.9540579890068983 |
| iozone stride-read 4 initial writers (kb/sec) | 125152.74 | 3468.09 | 1.972289140453497 | 125415.87 | 3468.09 | 1.9723472794950112 | 3.944636419948508 |
| iozone stride-read 4 rewriters (kb/sec) | 214943.89 | 7004.64 | 1.9674117743007256 | 212235.42 | 7004.64 | 1.966995895407091 | 3.9344076697078165 |
| iozone stride-read 4 stride readers (kb/sec) | 140667.78 | 11848.11 | 1.9157723964933548 | 136688.48 | 11848.11 | 1.9133203471133777 | 3.829092743606733 |
| iozone write/read 4 initial writers (kb/sec) | 124956.12 | 3524.04 | 1.9717977798926536 | 125412.2 | 3524.04 | 1.971900341434087 | 3.9436981213267406 |
| iozone write/read 4 re-readers (kb/sec) | 261256.23 | 13064.75 | 1.9499925800812483 | 281767.81 | 13064.75 | 1.9536329220857414 | 3.9036255021669897 |
| iozone write/read 4 readers (kb/sec) | 259474.42 | 13135.64 | 1.9493759731691471 | 281611.38 | 13135.64 | 1.9533554361332983 | 3.9027314093024454 |
| iozone write/read 4 rewriters (kb/sec) | 214943.89 | 7471.07 | 1.9652417661185904 | 212266.89 | 7471.07 | 1.964803413287866 | 3.9300451794064566 |
| 总分 |  |  | 39.13269632052901 |  |  | 39.138092508487084 | 78.27078882901611 |

### iozone-musl

| 测试点 | rv / result | rv / baseline | rv / score | la / result | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| iozone fwrite/fread 4 freaders (kb/sec) | 28763.35 | 7123.18 | 1.7523522121032493 | 15123.99 | 7123.18 | 1.5290144994806265 | 3.2813667115838756 |
| iozone fwrite/fread 4 fwriters (kb/sec) | 79787.91 | 3204.25 | 1.9598404068987394 | 84543.59 | 3204.25 | 1.9620994329670647 | 3.921939839865804 |
| iozone pwrite/pread 4 pread readers (kb/sec) | 236854.48 | 14183.61 | 1.94011677549861 | 228411.45 | 14183.61 | 1.9379032443426107 | 3.8780200198412205 |
| iozone pwrite/pread 4 pwrite writers (kb/sec) | 124908.88 | 3724.0 | 1.9701862669811785 | 124377.15 | 3724.0 | 1.9700588090336528 | 3.9402450760148313 |
| iozone pwritev/preadv 4 initial writers (kb/sec) | 124952.48 | 3609.25 | 1.9711150190856557 | 124136.29 | 3609.25 | 1.970925101757109 | 3.9420401208427647 |
| iozone pwritev/preadv 4 rewriters (kb/sec) | 213873.55 | 8305.9 | 1.9611644357144677 | 208809.75 | 8305.9 | 1.9602226428603071 | 3.921387078574775 |
| iozone random-read 4 initial writers (kb/sec) | 124970.66 | 3401.72 | 1.9727798508866001 | 124136.29 | 3401.72 | 1.9725968933017088 | 3.9453767441883087 |
| iozone random-read 4 random readers (kb/sec) | 136657.58 | 11082.03 | 1.9189065838865287 | 131020.91 | 11082.03 | 1.9154178520054548 | 3.8343244358919835 |
| iozone random-read 4 random writers (kb/sec) | 120615.32 | 7140.81 | 1.9407968241513598 | 118600.28 | 7140.81 | 1.939790951589659 | 3.8805877757410188 |
| iozone random-read 4 rewriters (kb/sec) | 213873.55 | 7196.32 | 1.9663524545227775 | 208769.14 | 7196.32 | 1.965529771306238 | 3.931882225829016 |
| iozone read-backwards 4 initial writers (kb/sec) | 124967.02 | 3331.39 | 1.9733418465127839 | 124136.29 | 3331.39 | 1.9731634480134697 | 3.9465052945262533 |
| iozone read-backwards 4 reverse readers (kb/sec) | 136750.06 | 10743.42 | 1.921437548180966 | 130609.08 | 10743.42 | 1.9177436974519688 | 3.839181245632935 |
| iozone read-backwards 4 rewriters (kb/sec) | 213862.91 | 4906.05 | 1.9770598370703925 | 208769.14 | 4906.05 | 1.9765001187436035 | 3.953559955813996 |
| iozone stride-read 4 initial writers (kb/sec) | 124952.48 | 3468.09 | 1.9722447285560079 | 124136.29 | 3468.09 | 1.972062239011654 | 3.9443069675676616 |
| iozone stride-read 4 rewriters (kb/sec) | 213873.55 | 7004.64 | 1.9672486850290745 | 208769.14 | 7004.64 | 1.966447914667848 | 3.9336965996969226 |
| iozone stride-read 4 stride readers (kb/sec) | 136706.52 | 11848.11 | 1.913331785492016 | 130442.27 | 11848.11 | 1.9091697039617603 | 3.822501489453776 |
| iozone write/read 4 initial writers (kb/sec) | 124970.66 | 3524.04 | 1.971801061145072 | 124136.29 | 3524.04 | 1.9716115247201282 | 3.9434125858652003 |
| iozone write/read 4 re-readers (kb/sec) | 237355.36 | 13064.75 | 1.9449570045521618 | 230381.53 | 13064.75 | 1.9432908098144848 | 3.888247814366647 |
| iozone write/read 4 readers (kb/sec) | 236525.45 | 13135.64 | 1.944464158085314 | 229957.27 | 13135.64 | 1.9428779094481337 | 3.8873420675334476 |
| iozone write/read 4 rewriters (kb/sec) | 213862.91 | 7471.07 | 1.9650660790129528 | 208759.0 | 7471.07 | 1.9642119860700618 | 3.9292780650830146 |
| 总分 |  |  | 38.9045635633659 |  |  | 38.660638550547546 | 77.56520211391346 |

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
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.8274503892039196 | 0.118578071 | 1.817267815058317 | 3.6447182042622366 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.8603586606653075 | 0.107088632 | 1.8561527987396458 | 3.7165114594049533 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.767095134910396 | 0.36015349 | 1.76417268648431 | 3.5312678213947057 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.7951766335992645 | 0.384919462 | 1.793392312285836 | 3.5885689458851004 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0903000764461948 | 0.096989785 | 1.1158300845805567 | 2.2061301610267514 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.033840367694989 | 0.09632549 | 1.0496052498668835 | 2.0834456175618725 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.043360351843085 | 0.014186324 | 1.0594328735195955 | 2.1027932253626807 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.4111216763892616 | 0.010810043 | 1.47258859192327 | 2.8837102683125315 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9972232267247745 | 2.9972232267247745 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.8725358217776644 | 1.284791557 | 1.999420256152882 | 3.8719560779305464 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.3503583140072881 | 1.006433722 | 1.320849098098881 | 2.671207412106169 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.371483249971507 | 0.088259223 | 1.3654790049533974 | 2.7369622549249044 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.7894470078293478 | 0.083251251 | 1.7889589671151007 | 3.578405974944449 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.2574163257609354 | 0.767822967 | 1.2577247953042803 | 2.5151411210652155 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.6084993693324392 | 0.765147171 | 1.6089113554338685 | 3.2174107247663075 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.3512162448572127 | 0.025313365 | 1.351364387942891 | 2.7025806328001036 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.973724776826919 | 0.036977802 | 1.931482406661164 | 3.9052071834880833 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.992690680826083 | 0.109599811 | 1.982246228508551 | 3.974936909334634 |
| 总分 |  | 36.39607508194182 |  | 37.5321021393542 | 73.92817722129602 |

### libcbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| libc-bench b_malloc_big1 (0) (seconds) | 0.118578071 | 1.6811366580588074 | 0.118578071 | 1.6828522366500631 | 3.3639888947088705 |
| libc-bench b_malloc_big2 (0) (seconds) | 0.107088632 | 1.711681815115539 | 0.107088632 | 1.713659616083246 | 3.425341431198785 |
| libc-bench b_malloc_bubble (0) (seconds) | 0.36015349 | 1.5207709912793015 | 0.36015349 | 1.7166802409717035 | 3.237451232251005 |
| libc-bench b_malloc_sparse (0) (seconds) | 0.384919462 | 1.3421501768595947 | 0.384919462 | 1.7426069872247716 | 3.0847571640843663 |
| libc-bench b_malloc_thread_local (0) (seconds) | 0.096989785 | 1.0 | 0.096989785 | 1.0 | 2.0 |
| libc-bench b_malloc_thread_stress (0) (seconds) | 0.09632549 | 1.0 | 0.09632549 | 1.0 | 2.0 |
| libc-bench b_malloc_tiny1 (0) (seconds) | 0.014186324 | 1.0 | 0.014186324 | 1.5137648061612015 | 2.5137648061612015 |
| libc-bench b_malloc_tiny2 (0) (seconds) | 0.010810043 | 1.1710763777720403 | 0.010810043 | 1.5387881435809274 | 2.7098645213529675 |
| libc-bench b_pthread_create_serial1 (0) (seconds) | 0.892420718 | 1.0 | 0.892420718 | 1.9995809151530701 | 2.99958091515307 |
| libc-bench b_pthread_createjoin_serial1 (0) (seconds) | 1.284791557 | 1.8457070340165693 | 1.284791557 | 1.999374692341631 | 3.8450817263582002 |
| libc-bench b_pthread_createjoin_serial2 (0) (seconds) | 1.006433722 | 1.7888482913930024 | 1.006433722 | 1.7819641818400833 | 3.5708124732330857 |
| libc-bench b_pthread_uselesslock (0) (seconds) | 0.080551368 | 1.0 | 0.080551368 | 1.0 | 2.0 |
| libc-bench b_regex_compile ("(a\|b\|c)*d*b") (seconds) | 0.088259223 | 1.0 | 0.088259223 | 1.0 | 2.0 |
| libc-bench b_regex_search ("(a\|b\|c)*d*b") (seconds) | 0.083251251 | 1.0 | 0.083251251 | 1.0 | 2.0 |
| libc-bench b_regex_search ("a{25}b") (seconds) | 0.286712251 | 1.0 | 0.286712251 | 1.0 | 2.0 |
| libc-bench b_stdio_putcgetc (0) (seconds) | 0.767822967 | 1.432315105520932 | 0.767822967 | 1.433935452988345 | 2.866250558509277 |
| libc-bench b_stdio_putcgetc_unlocked (0) (seconds) | 0.765147171 | 1.4958273197353296 | 0.765147171 | 1.5105129389545897 | 3.006340258689919 |
| libc-bench b_string_memset (0) (seconds) | 0.025313365 | 1.0 | 0.025313365 | 1.2261459509630583 | 2.2261459509630583 |
| libc-bench b_string_strchr (0) (seconds) | 0.012811332 | 1.0 | 0.012811332 | 1.0 | 2.0 |
| libc-bench b_string_strlen (0) (seconds) | 0.013459429 | 1.0 | 0.013459429 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.013963025 | 1.0 | 0.013963025 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaaaaaaaaaaaaac") (seconds) | 0.011749838 | 1.0 | 0.011749838 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("aaaaaaaaaaaaaacccccccccccc") (seconds) | 0.011944437 | 1.0 | 0.011944437 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("abcdefghijklmnopqrstuvwxyz") (seconds) | 0.011402239 | 1.0 | 0.011402239 | 1.0 | 2.0 |
| libc-bench b_string_strstr ("azbycxdwevfugthsirjqkplomn") (seconds) | 0.020868089 | 1.0 | 0.020868089 | 1.0 | 2.0 |
| libc-bench b_utf8_bigbuf (0) (seconds) | 0.036977802 | 1.0 | 0.036977802 | 1.0 | 2.0 |
| libc-bench b_utf8_onebyone (0) (seconds) | 0.109599811 | 1.0 | 0.109599811 | 1.0 | 2.0 |
| 总分 |  | 31.989513769751117 |  | 34.859866162912695 | 66.8493799326638 |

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
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.9980168414410624 | 978.2374643 | 1.9976883935828218 | 3.995705235023884 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.8597073837638782 | 127.244 | 1.8530720644781358 | 3.712779448242014 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.9458828304580489 | 141.9106 | 1.9423489154439486 | 3.8882317459019973 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.9952082053003326 | 920010.2 | 1.9888370802845448 | 3.9840452855848776 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.7145185384087567 | 2004.3333 | 1.4041909097653569 | 3.1187094481741138 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.8762913942431123 | 4409.188 | 1.7343274997573248 | 3.610618894000437 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.7868563021613715 | 56.05561 | 1.8031222923093693 | 3.5899785944707405 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.9221463934283598 | 18.84948 | 1.8707391397534574 | 3.792885533181817 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.9221185725806702 | 25.89064 | 1.9317359478174352 | 3.853854520398105 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.925524778706551 | 29.54674 | 1.9184884694555135 | 3.8440132481620646 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.9355591945657449 | 501.2352 | 1.9430628575167905 | 3.8786220520825356 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.9463648687214612 | 16.8192 | 1.9432910007610351 | 3.889655869482496 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.9794408786226665 | 425.2565 | 1.9802472155040547 | 3.9596880941267214 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.9339036316246365 | 9.25013 | 1.9306820552792232 | 3.86458568690386 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.950466740896434 | 16.87553 | 1.9473912819330712 | 3.897858022829505 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.4759293966688727 | 1037.403 | 1.476117300097969 | 2.9520466967668417 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.7230101156711444 | 187.0208 | 1.7214963068858709 | 3.4445064225570152 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.8481755434101441 | 40.77077 | 1.8366476767546946 | 3.684823220164839 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.858881516328366 | 43.86385 | 1.8479385644442976 | 3.7068200807726637 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.9648399612027159 | 41.24 | 1.9565955383123181 | 3.921435499515034 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.870364401687734 | 47.74923 | 1.8611495934070559 | 3.73151399509479 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.8511328931131767 | 41.58071 | 1.8405510632213833 | 3.6916839563345603 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.9993048394891615 | 8703.026 | 1.9992577294380138 | 3.9985625689271753 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.8491800290968028 | 41.04231 | 1.8374847809492205 | 3.6866648100460235 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.9979709634366933 | 2952.14 | 1.9978151442682257 | 3.995786107704919 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 1.0 | 2.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 1.0 | 2.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.9926989535166708 | 4109.0 | 1.9919688488683378 | 3.9846678023850086 |
| 总分 |  | 59.12349516854456 |  | 58.55624767028947 | 117.679742838834 |

### lmbench-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| lmbench Pagefaults on /var/tmp/XXX:(microseconds) | 978.2374643 | 1.9980437265287427 | 978.2374643 | 1.9976771488693432 | 3.995720875398086 |
| lmbench Pipe bandwidth:(MB/sec) | 127.244 | 1.859597475393918 | 127.244 | 1.8527711568278065 | 3.7123686322217244 |
| lmbench Pipe latency:(microseconds) | 141.9106 | 1.9449329366516666 | 141.9106 | 1.9412580878383996 | 3.886191024490066 |
| lmbench Process fork+/bin/sh -c:(microseconds) | 920010.2 | 1.9965190603321572 | 920010.2 | 1.9947217976496348 | 3.9912408579817917 |
| lmbench Process fork+execve:(microseconds) | 2004.3333 | 1.7743350868840029 | 2004.3333 | 1.7554881216612028 | 3.5298232085452055 |
| lmbench Process fork+exit:(microseconds) | 4409.188 | 1.9003130508383856 | 4409.188 | 1.8917034156856092 | 3.792016466523995 |
| lmbench Select on 100 fd's:(microseconds) | 56.05561 | 1.7714055738578174 | 56.05561 | 1.7795671120160854 | 3.550972685873903 |
| lmbench Signal handler installation:(microseconds) | 18.84948 | 1.9325763893751977 | 18.84948 | 1.9338761599789491 | 3.866452549354147 |
| lmbench Signal handler overhead:(microseconds) | 25.89064 | 1.9221147101809766 | 25.89064 | 1.931782296613757 | 3.8538970067947336 |
| lmbench Simple fstat:(microseconds) | 29.54674 | 1.928235737682059 | 29.54674 | 1.9152326111103966 | 3.8434683487924555 |
| lmbench Simple open/close:(microseconds) | 501.2352 | 1.936076516573457 | 501.2352 | 1.9440769522970454 | 3.8801534688705024 |
| lmbench Simple read:(microseconds) | 16.8192 | 1.9446941590563165 | 16.8192 | 1.9416262366818873 | 3.8863203957382035 |
| lmbench Simple stat:(microseconds) | 425.2565 | 1.9787128474226732 | 425.2565 | 1.9802185269360961 | 3.9589313743587695 |
| lmbench Simple syscall:(microseconds) | 9.25013 | 1.9336766077882148 | 9.25013 | 1.9304658421016785 | 3.8641424498898935 |
| lmbench Simple write:(microseconds) | 16.87553 | 1.948795682268942 | 16.87553 | 1.9457380005250207 | 3.8945336827939627 |
| lmbench bw_file_rd io_only | 71703.7 | 1.0 | 71703.7 | 1.0 | 2.0 |
| lmbench bw_file_rd open2close | 2637.494 | 1.0 | 2637.494 | 1.0 | 2.0 |
| lmbench bw_mmap_rd mmap_only | 1037.403 | 1.4759293966688727 | 1037.403 | 1.476117300097969 | 2.9520466967668417 |
| lmbench bw_mmap_rd open2close | 187.0208 | 1.7246170836216925 | 187.0208 | 1.7206935587449035 | 3.445310642366596 |
| lmbench context switch 16:(microseconds) | 40.77077 | 1.8481755434101441 | 40.77077 | 1.836402402996068 | 3.684577946406212 |
| lmbench context switch 24:(microseconds) | 43.86385 | 1.858881516328366 | 43.86385 | 1.8479385644442976 | 3.7068200807726637 |
| lmbench context switch 2:(microseconds) | 41.24 | 1.9648399612027159 | 41.24 | 1.9556256062075654 | 3.9204655674102815 |
| lmbench context switch 32:(microseconds) | 47.74923 | 1.870364401687734 | 47.74923 | 1.8617778757898296 | 3.7321422774775637 |
| lmbench context switch 4:(microseconds) | 41.58071 | 1.8511328931131767 | 41.58071 | 1.8395890786857656 | 3.6907219717989426 |
| lmbench context switch 64:(microseconds) | 8703.026 | 1.9993036904635237 | 8703.026 | 1.999256580412376 | 3.9985602708759 |
| lmbench context switch 8:(microseconds) | 41.04231 | 1.8491800290968028 | 41.04231 | 1.8374847809492205 | 3.6866648100460235 |
| lmbench context switch 96:(microseconds) | 2952.14 | 1.9979709634366933 | 2952.14 | 1.9978083695217705 | 3.995779332958464 |
| lmbench fs latency 0k create | 24573 | 1.0 | 24573 | 1.0 | 2.0 |
| lmbench fs latency 0k remove | 30703 | 1.0 | 30703 | 1.0 | 2.0 |
| lmbench fs latency 10k create | 11723 | 1.0 | 11723 | 1.0 | 2.0 |
| lmbench fs latency 10k remove | 23688 | 1.0 | 23688 | 1.0 | 2.0 |
| lmbench fs latency 1k create | 15130 | 1.0 | 15130 | 1.0 | 2.0 |
| lmbench fs latency 1k remove | 255558 | 1.0 | 255558 | 1.0 | 2.0 |
| lmbench fs latency 4k create | 13265 | 1.0 | 13265 | 1.0 | 2.0 |
| lmbench fs latency 4k remove | 126595 | 1.0 | 126595 | 1.0 | 2.0 |
| lmbench lat_mmap:(microseconds) | 4109.0 | 1.9926989535166708 | 4109.0 | 1.9919688488683378 | 3.9846678023850086 |
| 总分 |  | 59.20312399338091 |  | 59.100866433511015 | 118.30399042689191 |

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
| clock_nanosleep02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| epoll_wait02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| futex_wait05 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| nanosleep01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| poll02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| pselect01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| pselect01_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| 总分 |  |  | 5222 |  |  | 5222 | 10444 |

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
| clock_nanosleep02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| epoll_wait02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| futex_wait05 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| nanosleep01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| poll02 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| pselect01 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
| pselect01_64 | 7 | 7 | 7 | 7 | 7 | 7 | 14 |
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
| 总分 |  |  | 5222 |  |  | 5226 | 10448 |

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
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.8117183658120317 | 390.53 | 1.8231623656839084 | 3.63488073149594 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.7875123855814459 | 2017.98 | 1.810168592279862 | 3.597680977861308 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.4011413982128107 | 79.75 | 1.2839827617166457 | 2.6851241599294564 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.7490702017380473 | 2070.62 | 1.7761213556279971 | 3.5251915573660444 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.8009986250814096 | 27.5 | 1.8414711477488903 | 3.6424697728303 |
| 总分 |  | 8.550440976425746 |  | 8.534906223057304 | 17.08534719948305 |

### netperf-musl

| 测试点 | rv / baseline | rv / score | la / baseline | la / score | 总分 |
| --- | --- | --- | --- | --- | --- |
| netperf TCP_CRR (Trans. Rate/sec) | 390.53 | 1.814298621017594 | 390.53 | 1.8245739338238598 | 3.6388725548414538 |
| netperf TCP_RR (Trans. Rate/sec) | 2017.98 | 1.787776075248745 | 2017.98 | 1.8089167993909518 | 3.5966928746396967 |
| netperf TCP_STREAM (Throughput 10^6bits/sec) | 79.75 | 1.439800505760045 | 79.75 | 1.4572614672655506 | 2.8970619730255955 |
| netperf UDP_RR (Trans. Rate/sec) | 2070.62 | 1.7639695053279043 | 2070.62 | 1.7884491014843975 | 3.552418606812302 |
| netperf UDP_STREAM (Trans. Rate/sec) | 27.5 | 1.812568157033806 | 27.5 | 1.8442102877860866 | 3.6567784448198926 |
| 总分 |  | 8.618412864388095 |  | 8.723411589750846 | 17.34182445413894 |
