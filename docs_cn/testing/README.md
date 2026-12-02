# 测试与评测

- [希冀平台赛题](contest.md)：提交、`make all` 构建、QEMU 参数和串口输出约定。
- [离线构建验证](../development/README.md)：验证平台过滤隐藏文件后仍能构建。

使用与目标架构匹配的比赛 EXT4 测试盘运行：

```sh
make TEST_IMAGE=/path/to/sdcard-rv.img test-rv
make TEST_IMAGE_LA=/path/to/sdcard-la.img test-la
```

`TEST_ONLY=ltp:<用例名>` 用于定向回归；去掉该变量以执行常规启动测试脚本。离线构建验证只覆盖产物生成；运行进度、退出和计分以 QEMU 串口与平台结果为准。
