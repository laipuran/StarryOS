use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write as _},
    num::NonZeroU32,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Result, anyhow, ensure};
use clap::{Args, Subcommand, ValueEnum};
use serde_json::{Value, json};

use crate::{
    campaign::Campaign,
    import,
    lifecycle::{self, InvocationSpec, ProbeOptions, RunSpec},
    output::{self, ExitClass, ExitStatus},
    presentation,
    probe::Builtin,
};

#[derive(Clone, Copy, ValueEnum)]
pub enum Arch {
    Rv,
    La,
    All,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Libc {
    Musl,
    Glibc,
    #[value(alias = "both")]
    All,
}

impl Libc {
    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Musl => &["musl"],
            Self::Glibc => &["glibc"],
            Self::All => &["musl", "glibc"],
        }
    }
}

#[derive(Args)]
pub struct Regression {
    /// 目标架构（rv、la 或 all）。
    arch: Arch,
    /// 整轮执行调用（含容器内构建与运行）的宿主时限（秒），覆盖 FULL_TIMEOUT；默认 86400。
    #[arg(long)]
    timeout: Option<NonZeroU32>,
    /// 可重复；把未跟踪的构建输入纳入快照与 combined.patch（相对仓库路径）。
    #[arg(long)]
    input: Vec<PathBuf>,
    /// 可重复；在隔离工作树中依次应用补丁，冲突即停。
    #[arg(long)]
    patch: Vec<PathBuf>,
    /// 将容器构建与 QEMU 的过程输出同时送到终端 stderr。
    #[arg(long)]
    verbose: bool,
    /// 抑制默认 stderr 进度；保留最终 stdout 摘要与失败/错误 stderr 诊断。
    ///
    /// 可与 --verbose 同用，此时仍输出过程日志但不输出进度行。
    #[arg(long)]
    quiet: bool,
    /// 自定义结果根目录；创建并规范化后把 campaign-<id> 输出在其下，默认 /tmp/opencode。
    ///
    /// 只改变结果位置，不改变 Campaign 内部哈希布局、manifest、恢复或 campaign 重建。
    #[arg(long)]
    results_dir: Option<PathBuf>,
    /// 跳过每个 attempt 完成后的自动索引导入；原始证据和人类摘要仍保留。
    #[arg(long)]
    no_import: bool,
}

#[derive(Args)]
pub struct Shards {
    /// 可重复；把未跟踪的构建输入纳入快照与 combined.patch（相对仓库路径）。
    #[arg(long)]
    input: Vec<PathBuf>,
    /// 并行分片数（1..=64，默认 8）；TEST_CPU_AFFINITY 要求为 1。
    #[arg(short = 'j', long, default_value_t = 8, value_parser = clap::value_parser!(u8).range(1..=64))]
    jobs: u8,
    /// 自定义结果根目录，默认 /tmp/opencode/starryos-shards（或 TEST_RESULTS_DIR）。
    #[arg(long)]
    results_dir: Option<PathBuf>,
    /// 每个普通脚本分片的时限（秒，默认 TEST_TIMEOUT 或 1800）。
    #[arg(long)]
    timeout: Option<NonZeroU32>,
    /// 每个 LTP 批次的时限（秒，默认 TEST_LTP_TIMEOUT 或 300）。
    #[arg(long)]
    ltp_timeout: Option<NonZeroU32>,
    /// 将容器构建、子进程与客体的原始输出实时写到 stderr（仍写入过程日志）。
    #[arg(long)]
    verbose: bool,
    /// 抑制默认 stderr 进度与心跳；保留最终摘要和失败/错误诊断。
    ///
    /// 可与 --verbose 同用，此时仍输出原始过程日志但不输出进度/心跳。
    #[arg(long)]
    quiet: bool,
}

#[derive(Subcommand)]
pub enum Action {
    /// 按竞赛顺序运行到指定 LTP 状态行，保存前序证据后停止，不导入完整回归。
    #[command(after_help = "示例：just xtest prefix la --libc musl --stop-after futex_wait01")]
    Prefix {
        #[arg(value_parser = ["rv", "la"])]
        arch: String,
        /// glibc 会先执行完整 musl 前序。
        #[arg(long, default_value = "musl", value_parser = ["musl", "glibc"])]
        libc: String,
        /// 竞赛清单内的精确文件名；遇到 TIMEOUT 仍等待组长状态。
        #[arg(long, value_parser = filename)]
        stop_after: String,
        /// 容器构建和运行的总时限（秒）。
        #[arg(long, default_value = "86400")]
        timeout: NonZeroU32,
        #[arg(long, default_value = "/tmp/opencode")]
        results_dir: PathBuf,
    },
    /// 从 Campaign 根目录原件重建请求覆盖与 attempt 历史
    #[command(
        about = "从 Campaign 根目录原件重建请求覆盖与 attempt 历史",
        after_help = "示例：\n  just xtest campaign /tmp/opencode/campaign-<id>\n\n输出为直接由原件重建的 JSON 覆盖摘要，不读写索引。"
    )]
    Campaign {
        /// Campaign 根目录（包含 campaign.json 与 attempts/）。
        directory: PathBuf,
    },
    /// 通过私有辅助盘运行 C 或 shell 探针
    #[command(
        about = "通过私有辅助盘运行 C 或 shell 探针",
        long_about = "通过私有辅助盘运行 C 或 shell 探针，按架构/libc 顺序输出每个目标的类型（内置/自定义/guest）、结论、断言摘要、失败原因与 `证据目录：` 路径。仓库内 `tests/probes/pipe-atomicity.c` 与 `tests/probes/unix_abstract_bind_regression.c` 是内置探针；其他 `.c` 源在容器内交叉编译为 `probe.c`，`--guest` 或非 `.c` 源作为客体 shell 脚本运行。默认不把容器、编译或客体原始输出刷到终端，原始过程写入过程日志；`--verbose` 实时写到 stderr，`--quiet` 抑制进度与心跳但保留最终摘要和必要错误，二者可同时使用。长任务等待期间在 stderr 周期性输出带已耗时和当前目标的自然语言心跳（默认 30 秒，可用 `XTEST_HEARTBEAT_INTERVAL_SECS` 覆盖间隔）。\n\n使用 `--json`（子命令前后均可）时 stdout 只输出一个信封文档，人类摘要、进度、心跳、子进程输出和诊断写 stderr；稳定字段、退出码、`exit_class` 与 jq 示例见 docs_cn/testing/README.md。顶层和每个 target 的 `exit_class` 区分 success/test_failure/infrastructure_failure/cancelled：编译失败、证据缺失/畸形、基础设施失败或内置检查无法完成为 infrastructure_failure，客体非零、自定义断言失败或内置专用断言失败为 test_failure。编译失败、客体非零、证据缺失或内置断言失败仍输出合法 JSON 并退出非零。",
        after_help = "示例：\n  just xtest probe rv tests/probes/pipe-atomicity.c\n  just xtest probe all tests/probes/unix_abstract_bind_regression.c --libc all\n  just xtest --json probe rv tests/probes/pipe-atomicity.c | jq -r '.data.targets[] | [.arch, .libc, .assertions.status] | @tsv'\n\n完整参数、内置/自定义/guest 校验与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Probe {
        /// 目标架构（rv、la 或 all）。
        arch: Arch,
        /// 探针源码路径（仓库相对或绝对）。
        source: PathBuf,
        /// 可重复；把未跟踪输入纳入快照与 combined.patch（相对仓库路径）。
        #[arg(long)]
        input: Vec<PathBuf>,
        /// 可重复；在隔离工作树中依次应用补丁，冲突即停。
        #[arg(long)]
        patch: Vec<PathBuf>,
        /// 目标 libc；默认 Unix 内置探针为 all（两套），其他探针为 musl。
        #[arg(long)]
        libc: Option<Libc>,
        /// 把源文件作为客体 shell 脚本运行（即使后缀是 .c）；内置探针不能用。
        #[arg(long)]
        guest: bool,
        /// 可重复；替换默认 C 编译参数。
        #[arg(long = "cflag", allow_hyphen_values = true)]
        cflag: Vec<String>,
        /// 将容器、构建与客体的原始输出实时写到 stderr（仍写入过程日志）。
        #[arg(long)]
        verbose: bool,
        /// 抑制默认 stderr 进度与心跳；保留最终摘要和失败/错误诊断。
        ///
        /// 可与 --verbose 同用，此时仍输出原始过程日志但不输出进度/心跳。
        #[arg(long)]
        quiet: bool,
    },
    /// 在每架构/libc 的独立客体中按顺序重放指定 LTP 文件名
    #[command(
        about = "在每架构/libc 的独立客体中按顺序重放指定 LTP 文件名",
        long_about = "先按请求的架构/libc 在准备好的容器环境（含 `--patch`/`--input` 语义）中运行 `scripts/full_run.py --plan <arch>` 预检公开盘 LTP 清单；缺失用例时在启动 VM 前一次列出全部缺失项并退出 1，不生成 Campaign。合法重复文件名与原顺序保留。\n\n默认把 `campaign-<id>` 写到 `/tmp/opencode` 或 `--results-dir <DIR>` 下，每组启动前后向 stderr 输出 `[arch libc]` 进度；`--quiet` 抑制进度与心跳，`--verbose` 追加容器/QEMU 原始输出到 stderr，二者可同时使用（仍输出过程日志但不输出进度行）。长任务等待期间周期性输出带已耗时和当前组的自然语言心跳（默认 30 秒，可用 `XTEST_HEARTBEAT_INTERVAL_SECS` 覆盖间隔）。每个 attempt 完成后立即自动导入索引，并在非 JSON 输出中打印其运行 ID 与可复制的 `xtest report <id>` 命令；`--no-import` 跳过导入，`--db <路径>` 让自动导入和打印命令使用同一索引。单个 attempt 导入失败只标记该 attempt 并保留原件与错误，继续后续 attempt，最终按基础设施失败处理；中断或后续失败时此前已完成 attempt 已入库可查询。\n\n退出码/exit_class：0/success = 执行完整且所有用例为 passing/skipped/partial_skip；2/test_failure = 执行完整但存在 failed/timeout/warning/no_assertions/cleanup_unknown/conflict 等测试失败结果；1/cancelled = 被中断；1/infrastructure_failure = 执行不完整、基础设施/子进程错误、源树冲突、缺 manifest、预检失败、自动导入失败或证据无法解析。`summary.json` 的 complete 仍只表示执行覆盖完整。\n\n`--json`（子命令前后均可）stdout 只输出一个信封文档，进度、心跳、错误诊断和 `--verbose` 日志写 stderr；`attempts[].import` 反映每个 attempt 的导入状态。字段、退出分类和 jq 示例见 docs_cn/testing/README.md。",
        after_help = "示例：\n  just xtest run all --libc both ppoll01 epoll_create02\n  just xtest run rv --libc musl --results-dir /tmp/opencode/143-epoll ppoll01\n  just xtest --json run rv --libc musl ppoll01 | jq -r '.data.attempts[].cases[] | [.name, .outcome, .assertions.TFAIL] | @tsv'\n  just xtest run rv --libc musl --recover <Campaign 根目录> ppoll01 epoll_create02\n\n完整参数、退出码与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Run {
        #[command(flatten)]
        regression: Regression,
        /// 只运行指定 libc；all 表示 musl 与 glibc（both 为其别名），默认 all。
        #[arg(long, default_value = "all")]
        libc: Libc,
        /// 恢复原 Campaign：复用原请求与计划，只派发未启动位置；需保持源码、参数、补丁和顺序一致。
        #[arg(long)]
        recover: Option<PathBuf>,
        /// 精确的 LTP 文件名（可重复，保持原顺序，重复项按序号区分）。
        #[arg(required = true, value_parser = filename)]
        cases: Vec<String>,
    },
    /// 运行无过滤完整流程（每架构包含 musl 与 glibc）
    #[command(
        about = "运行无过滤完整流程（每架构包含 musl 与 glibc）",
        long_about = "走公开盘无过滤流程，每架构包含两套 libc；不执行 `run` 的 LTP 文件名预检。结果默认写到 `/tmp/opencode/campaign-<id>` 或 `--results-dir <DIR>` 下，进度输出 `[arch full]`；每个 attempt 完成后立即自动导入并打印其运行 ID 与 `xtest report <id>` 命令，最终输出自然语言摘要；`--quiet`/`--verbose`/`--no-import`/`--db` 语义与 `run` 相同（含 `XTEST_HEARTBEAT_INTERVAL_SECS` 心跳间隔覆盖）。单个 attempt 导入失败只标记该 attempt 并保留原件与错误，继续后续 attempt，最终按基础设施失败处理；中断或后续失败时此前已完成 attempt 已入库可查询。\n\n退出码/exit_class：0/success = 执行完整且所有用例为 passing/skipped/partial_skip；2/test_failure = 执行完整但存在 failed/timeout/warning/no_assertions/cleanup_unknown/conflict 等测试失败结果；1/cancelled = 被中断；1/infrastructure_failure = 执行不完整、基础设施/子进程错误、源树冲突、缺 manifest、自动导入失败或证据无法解析。`summary.json` 的 complete 仍只表示执行覆盖完整。\n\n`--json` 与 `run` 使用相同信封和字段，见 docs_cn/testing/README.md。",
        after_help = "示例：\n  just xtest full rv\n  just xtest full all --results-dir /tmp/opencode/full-results\n  just test-full rv\n  just xtest --json full rv | jq -r '.data.attempts[] | [.arch, .complete, .outcome] | @tsv'\n\n完整参数、退出码与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Full {
        #[command(flatten)]
        regression: Regression,
    },
    /// 并行扫描公开盘分片，或选择 LTP 文件/显式分片
    #[command(
        about = "并行扫描公开盘分片，或选择 LTP 文件/显式分片",
        long_about = "按架构并行运行公开盘脚本分片和 LTP 批次：`-j/--jobs` 默认 8，`TEST_BATCH_SIZE` 默认每批 32 个 LTP 文件，要求 `SNAPSHOT=y`。可用 `ltp:<libc>:<文件名>`、`ltp-batch:<libc>:<逗号分隔文件名>` 等显式选择器，或配合 `--libc` 传裸 LTP 文件名。默认在 stderr 输出当前分片进度与周期性耗时心跳（默认 30 秒，可用 `XTEST_HEARTBEAT_INTERVAL_SECS` 覆盖间隔），默认最终 stdout 摘要给出覆盖/完成/失败分片数量、失败分片详情、证据目录和下一步；构建、容器与分片原始输出默认只写各证据日志和过程日志，`--verbose` 实时写到 stderr，`--quiet` 抑制进度与心跳但保留最终摘要和必要错误，二者可同时使用。\n\n`--json`（子命令前后均可）stdout 只输出一个信封文档，`证据目录：`、分片进度、摘要和诊断写 stderr；失败或恢复拒绝也尽量输出合法 JSON 并保留退出码。顶层 `exit_class` 区分 success/shard_failure/cancelled/infrastructure_failure：已启动分片执行失败为 shard_failure，构建/finish 失败、资源保护/准入中止及恢复/参数/证据拒绝为 infrastructure_failure，信号中断为 cancelled。字段、退出码与 jq 示例见 docs_cn/testing/README.md。",
        after_help = "示例：\n  just xtest scan rv -j 2 ltp-batch:musl:open10,openat01\n  just xtest scan rv --libc musl --results-dir /tmp/opencode/shards open10\n  just xtest --json scan rv --results-dir /tmp/opencode/shards ltp-batch:musl:open10 | jq -r '.data.shards[] | [.arch, .selector, .status, .return_code] | @tsv'\n\n完整参数、退出码与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Scan {
        /// 目标架构（rv、la 或 all）。
        arch: Arch,
        #[command(flatten)]
        shards: Shards,
        /// 配合裸 LTP 文件名使用，展开为 ltp:<libc>:<文件名>；显式选择器不能同时带 --libc。
        #[arg(long, requires = "cases")]
        libc: Option<Libc>,
        /// 裸 LTP 文件名或显式分片选择器（如 ltp:musl:open10、ltp-batch:musl:open10,openat01）。
        cases: Vec<String>,
    },
    /// 从 results.csv 恢复未启动的分片
    #[command(
        about = "从 results.csv 恢复未启动的分片",
        long_about = "读取原结果目录的 `manifest.json` 与 `results.csv`，按请求位置只重新调度未启动后缀；保留原日志和清单，新结果写入新的 `shards-<id>` 目录。要求 `SNAPSHOT=y`；缺少原件、分母缺行或来源冲突会拒绝恢复并给出清晰原因与下一步。默认进度与周期性耗时心跳（默认 30 秒，可用 `XTEST_HEARTBEAT_INTERVAL_SECS` 覆盖间隔）写 stderr，最终 stdout 摘要给出覆盖/完成/失败分片数量、失败分片详情和证据目录；`--quiet`/`--verbose` 与 `scan` 相同。\n\n`--json` 与 `scan` 共用信封和字段，`证据目录：`、分片进度、摘要和诊断写 stderr，`mode` 为 `resume` 并带 `resumed_from`/`source_results_csv`；顶层 `exit_class` 区分成功、分片失败、取消和基础设施失败（恢复/参数/证据拒绝为 infrastructure_failure）。没有未完成任务时 `no_unfinished_shards=true` 且退出 0。字段与示例见 docs_cn/testing/README.md。",
        after_help = "示例：\n  just xtest resume /tmp/opencode/starryos-shards/shards-<id>/results.csv -j 2\n  just xtest resume /tmp/opencode/starryos-shards/shards-<id>/results.csv --arch rv --results-dir /tmp/opencode/shards\n  TEST_RESUME_FROM=/tmp/opencode/starryos-shards/shards-<id>/results.csv just test-shards all 8\n\n完整参数、退出码与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Resume {
        /// 原结果目录中的 results.csv（同目录需有原 manifest.json 与分片日志）。
        csv: PathBuf,
        /// 只恢复指定架构（默认 all）。
        #[arg(long, default_value = "all")]
        arch: Arch,
        #[command(flatten)]
        shards: Shards,
    },
    /// 从单个 runner attempt 证据目录提取原请求并在当前工作树重放
    #[command(
        about = "从单个 runner attempt 证据目录提取原请求并在当前工作树重放",
        long_about = "只读取原 runner attempt 目录的归档原件，校验架构、libc、有序用例（含重复）与原件记录一致后，在当前工作树按标准 run 调度重新执行并生成新证据。不执行归档命令或脚本，不复用旧源码或补丁；可用可重复 `--input` 显式纳入当前树未跟踪输入，不读取旧补丁；Campaign 根目录、非 runner 证据、原件缺失或冲突时拒绝。默认结果写到 `/tmp/opencode` 或 `--results-dir <DIR>` 下，`--quiet`/`--verbose`/`--no-import`/`--db` 语义与 `run` 相同。",
        after_help = "示例：\n  just xtest replay /tmp/opencode/campaign-<id>/<run-id>\n  just xtest --json replay /tmp/opencode/campaign-<id>/<run-id> | jq -r '.data.attempts[] | [.arch, .libc, .path] | @tsv'\n\n完整参数、退出码与 JSON 字段见 docs_cn/testing/README.md。"
    )]
    Replay {
        /// 单个 runner attempt 证据目录（只读原件；不接受 Campaign 根目录）。
        directory: PathBuf,
        /// 整轮执行调用的宿主时限（秒），覆盖 FULL_TIMEOUT；默认 86400。
        #[arg(long)]
        timeout: Option<NonZeroU32>,
        /// 自定义结果根目录，默认 /tmp/opencode。
        #[arg(long)]
        results_dir: Option<PathBuf>,
        /// 可重复；把未跟踪的构建输入纳入快照与 combined.patch（相对仓库路径）。
        #[arg(long)]
        input: Vec<PathBuf>,
        /// 将容器构建与 QEMU 的过程输出实时写到 stderr。
        #[arg(long)]
        verbose: bool,
        /// 抑制默认 stderr 进度；保留最终 stdout 摘要与失败/错误 stderr 诊断。
        #[arg(long)]
        quiet: bool,
        /// 跳过执行完成后的自动索引导入。
        #[arg(long)]
        no_import: bool,
    },
}

fn runtime_elapsed_text(elapsed: std::time::Duration) -> String {
    format!("{:.2}s", elapsed.as_secs_f64())
}

fn filename(name: &str) -> Result<String, String> {
    if matches!(name, "" | "." | "..")
        || name.starts_with('-')
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
    {
        return Err(format!("expected an exact LTP filename: {name}"));
    }
    Ok(name.to_owned())
}

impl Regression {
    fn arches(&self) -> &'static [&'static str] {
        match self.arch {
            Arch::Rv => &["rv"],
            Arch::La => &["la"],
            Arch::All => &["rv", "la"],
        }
    }

    fn results_root(&self) -> PathBuf {
        self.results_dir
            .clone()
            .unwrap_or_else(|| "/tmp/opencode".into())
    }

    fn spec(&self, mode: &str, libc: Libc, cases: &[String]) -> RunSpec {
        let mut invocations = Vec::new();
        for arch in self.arches() {
            if mode == "runner" {
                for name in libc.names() {
                    invocations.push(InvocationSpec {
                        arch: (*arch).into(),
                        libc: Some((*name).into()),
                        cases: cases.to_vec(),
                    });
                }
            } else {
                invocations.push(InvocationSpec {
                    arch: (*arch).into(),
                    libc: None,
                    cases: Vec::new(),
                });
            }
        }
        RunSpec {
            mode: mode.into(),
            invocations,
            inputs: self.input.clone(),
            patches: self.patch.clone(),
            timeout: self.timeout.map(|value| value.get()),
            profile: None,
            timing_exclusive: false,
            verbose: self.verbose,
        }
    }
}

impl Shards {
    fn plan(
        self,
        arch: Arch,
        selectors: Vec<String>,
        resume: Option<PathBuf>,
    ) -> Result<crate::scan::Scan> {
        let arches: &'static [&'static str] = match arch {
            Arch::Rv => &["rv"],
            Arch::La => &["la"],
            Arch::All => &["rv", "la"],
        };
        let jobs = self.jobs as usize;
        let cpu = env::var("TEST_CPU_AFFINITY")
            .ok()
            .filter(|s| !s.is_empty())
            .map(|s| s.parse())
            .transpose()?;
        ensure!(
            cpu.is_none() || jobs == 1,
            "TEST_CPU_AFFINITY requires concurrency 1"
        );
        let batch_size = env::var("TEST_BATCH_SIZE")
            .unwrap_or_else(|_| "32".into())
            .parse()?;
        ensure!(
            (1..=256).contains(&batch_size),
            "batch size must be 1..=256"
        );
        let snapshot = env::var("SNAPSHOT").unwrap_or_else(|_| "y".into());
        ensure!(
            snapshot == "y",
            "scan/resume require SNAPSHOT=y because the public test image may be shared; got: {snapshot}"
        );
        let timeout =
            |arg: Option<NonZeroU32>, name: &str, default: &str| -> Result<std::time::Duration> {
                let value = match arg {
                    Some(seconds) => seconds.get() as f64,
                    None => env::var(name).unwrap_or_else(|_| default.into()).parse()?,
                };
                let duration = std::time::Duration::try_from_secs_f64(value)?;
                ensure!(!duration.is_zero(), "{name} must be positive");
                Ok(duration)
            };
        Ok(crate::scan::Scan {
            arches,
            selectors,
            resume,
            inputs: self.input,
            base: self
                .results_dir
                .or_else(|| {
                    env::var_os("TEST_RESULTS_DIR")
                        .filter(|s| !s.is_empty())
                        .map(PathBuf::from)
                })
                .unwrap_or_else(|| "/tmp/opencode/starryos-shards".into()),
            jobs,
            cpu,
            batch_size,
            snapshot,
            memory: env::var("MEM").unwrap_or_else(|_| "1G".into()),
            smp: env::var("SMP").unwrap_or_else(|_| "1".into()),
            script_timeout: timeout(self.timeout, "TEST_TIMEOUT", "1800")?,
            ltp_timeout: timeout(self.ltp_timeout, "TEST_LTP_TIMEOUT", "300")?,
            quiet: self.quiet,
            verbose: self.verbose,
        })
    }
}

fn scan_selectors(cases: Vec<String>, libc: Option<Libc>) -> Result<Vec<String>> {
    let mut selectors = Vec::new();
    for case in cases {
        if case.contains(':') {
            ensure!(libc.is_none(), "use --libc with filenames only");
            ensure!(
                case.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.,:+-".contains(&b)),
                "invalid selector: {case}"
            );
            selectors.push(case);
        } else {
            filename(&case).map_err(anyhow::Error::msg)?;
            for name in libc.unwrap_or(Libc::All).names() {
                selectors.push(format!("ltp:{name}:{case}"));
            }
        }
    }
    Ok(selectors)
}

fn probe_targets(arch: Arch, libc: Libc) -> Vec<(&'static str, &'static str)> {
    let arches: &[&'static str] = match arch {
        Arch::Rv => &["rv"],
        Arch::La => &["la"],
        Arch::All => &["rv", "la"],
    };
    let mut targets = Vec::new();
    for arch in arches {
        for abi in libc.names() {
            targets.push((*arch, *abi));
        }
    }
    targets
}

fn import_options(db: Option<PathBuf>, no_import: bool) -> Result<lifecycle::ImportOptions> {
    if no_import {
        return Ok(lifecycle::ImportOptions {
            database: None,
            explicit_database: false,
            no_import: true,
        });
    }
    match db {
        Some(database) => Ok(lifecycle::ImportOptions {
            database: Some(database),
            explicit_database: true,
            no_import: false,
        }),
        None => Ok(lifecycle::ImportOptions {
            database: Some(crate::store::default_db()?),
            explicit_database: false,
            no_import: false,
        }),
    }
}

fn replay_request(directory: &Path) -> Result<(String, String, Vec<String>)> {
    let canonical = directory.canonicalize().map_err(|error| {
        anyhow!(
            "replay rejected: cannot read attempt directory {}: {error}",
            directory.display()
        )
    })?;
    ensure!(
        canonical.is_dir(),
        "replay rejected: not an attempt evidence directory: {}",
        canonical.display()
    );
    ensure!(
        !canonical.join("campaign.json").is_file(),
        "replay rejected: expected a single runner attempt directory, not a Campaign root: {}",
        canonical.display()
    );
    let run = import::load(&canonical)
        .map_err(|error| anyhow!("replay rejected: invalid attempt evidence: {error:#}"))?;
    ensure!(
        run.mode == "runner",
        "replay rejected: only runner attempt directories are supported; evidence mode is `{}`",
        if run.mode.is_empty() {
            "unknown"
        } else {
            run.mode.as_str()
        }
    );
    ensure!(
        run.manifest.get("mode").and_then(Value::as_str) == Some("runner"),
        "replay rejected: manifest mode is not `runner`"
    );
    let diagnostics: BTreeSet<&str> = run.test_diagnostics.iter().map(String::as_str).collect();
    let blocking: Vec<&str> = run
        .errors
        .iter()
        .map(String::as_str)
        .filter(|message| !diagnostics.contains(message))
        .collect();
    ensure!(
        blocking.is_empty(),
        "replay rejected: original evidence has errors: {}",
        blocking.join("; ")
    );
    let attempt_errors: Vec<&str> = run
        .attempts
        .iter()
        .flat_map(|attempt| attempt.errors.iter().map(String::as_str))
        .collect();
    ensure!(
        attempt_errors.is_empty(),
        "replay rejected: original evidence has conflicting attempts: {}",
        attempt_errors.join("; ")
    );
    let arch = run.manifest["arch"]
        .as_str()
        .filter(|arch| matches!(*arch, "rv" | "la"))
        .map(str::to_owned)
        .ok_or_else(|| {
            anyhow!(
                "replay rejected: manifest arch is missing or unsupported: {}",
                run.manifest["arch"]
            )
        })?;
    let replay = run
        .manifest
        .get("replay")
        .filter(|value| value.is_object())
        .ok_or_else(|| anyhow!("replay rejected: manifest is missing the runner replay request"))?;
    let inputs_path = canonical.join("inputs.json");
    let inputs_bytes = fs::read(&inputs_path).map_err(|error| {
        anyhow!(
            "replay rejected: missing or unreadable inputs.json {}: {error}",
            inputs_path.display()
        )
    })?;
    let inputs: Value = serde_json::from_slice(&inputs_bytes)
        .map_err(|error| anyhow!("replay rejected: invalid inputs.json: {error}"))?;
    let inputs_object = inputs
        .as_object()
        .ok_or_else(|| anyhow!("replay rejected: inputs.json is not an object"))?;
    let inputs_arch = inputs_object
        .get("arch")
        .and_then(Value::as_str)
        .filter(|arch| matches!(*arch, "rv" | "la"))
        .ok_or_else(|| anyhow!("replay rejected: inputs.json arch is missing or unsupported"))?;
    ensure!(
        inputs_arch == arch.as_str(),
        "replay rejected: inputs.json arch `{inputs_arch}` does not match manifest arch `{arch}`"
    );
    let inputs_replay = inputs_object
        .get("replay")
        .filter(|value| value.is_object())
        .ok_or_else(|| anyhow!("replay rejected: inputs.json is missing the replay request"))?;
    ensure!(
        inputs_replay == replay,
        "replay rejected: inputs.json replay request does not match manifest replay request"
    );
    let libc = replay
        .get("libc")
        .and_then(Value::as_str)
        .filter(|libc| matches!(*libc, "musl" | "glibc"))
        .map(str::to_owned)
        .ok_or_else(|| {
            anyhow!(
                "replay rejected: replay libc is missing or unsupported: {}",
                replay.get("libc").unwrap_or(&Value::Null)
            )
        })?;
    let cases_value = replay
        .get("cases")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("replay rejected: replay cases are missing or not an array"))?;
    ensure!(
        !cases_value.is_empty(),
        "replay rejected: replay cases are empty"
    );
    let mut cases = Vec::with_capacity(cases_value.len());
    for (index, value) in cases_value.iter().enumerate() {
        let name = value.as_str().ok_or_else(|| {
            anyhow!(
                "replay rejected: replay case #{} is not a string",
                index + 1
            )
        })?;
        let name = filename(name).map_err(|error| anyhow!("replay rejected: {error}"))?;
        cases.push(name);
    }
    let expected = run
        .manifest
        .get("expected")
        .and_then(Value::as_object)
        .ok_or_else(|| anyhow!("replay rejected: manifest expected list is missing or invalid"))?;
    ensure!(
        expected.len() == 1 && expected.contains_key(libc.as_str()),
        "replay rejected: manifest expected list does not match replay libc `{libc}`"
    );
    let expected_cases = expected
        .get(libc.as_str())
        .and_then(Value::as_array)
        .ok_or_else(|| {
            anyhow!("replay rejected: manifest expected list for `{libc}` is not an array")
        })?;
    let expected_cases: Vec<&str> = expected_cases
        .iter()
        .map(|value| value.as_str())
        .collect::<Option<_>>()
        .ok_or_else(|| {
            anyhow!("replay rejected: manifest expected list contains a non-string case")
        })?;
    let requested: Vec<&str> = cases.iter().map(String::as_str).collect();
    ensure!(
        expected_cases == requested,
        "replay rejected: manifest expected list does not match replay request order or repetitions"
    );
    ensure!(
        run.attempts.len() == cases.len(),
        "replay rejected: original attempt count {} does not match requested {} cases",
        run.attempts.len(),
        cases.len()
    );
    for (index, (attempt, name)) in run.attempts.iter().zip(&cases).enumerate() {
        ensure!(
            attempt.ordinal == index + 1
                && attempt.arch.as_str() == arch.as_str()
                && attempt.libc.as_str() == libc.as_str()
                && attempt.name.as_str() == name.as_str(),
            "replay rejected: original attempt #{} does not match requested case `{name}`",
            index + 1
        );
    }
    Ok((arch, libc, cases))
}

fn execute_run_spec(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    results_dir: &Path,
    quiet: bool,
    json: bool,
    import: lifecycle::ImportOptions,
) -> Result<ExitCode> {
    let result = lifecycle::execute(
        root,
        spec,
        recover,
        env::var("XTEST_PARENT_RUN_ID").ok(),
        lifecycle::ExecuteOptions {
            results_dir,
            quiet,
            json,
            import,
        },
    )?;
    if json {
        output::emit(&result.json_data())?;
    }
    Ok(result.exit_code())
}

pub fn execute(action: Action, db: Option<PathBuf>, json: bool) -> Result<ExitCode> {
    let root = env::current_dir()?;
    ensure!(
        root.join("scripts/full_run.py").is_file(),
        "run xtest from the repository root"
    );
    match action {
        Action::Prefix {
            arch,
            libc,
            stop_after,
            timeout,
            results_dir,
        } => crate::prefix::execute(
            &root,
            &arch,
            &libc,
            &stop_after,
            timeout.get(),
            &results_dir,
            json,
        ),
        Action::Campaign { directory } => {
            let campaign = Campaign::open(&directory)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&campaign.rebuild(&directory)?)?
            );
            Ok(ExitCode::SUCCESS)
        }
        Action::Run {
            regression,
            libc,
            recover,
            ref cases,
        } => {
            let results_dir = regression.results_root();
            let quiet = regression.quiet;
            let import = import_options(db, regression.no_import)?;
            let spec = regression.spec("runner", libc, cases);
            execute_run_spec(
                &root,
                &spec,
                recover.as_deref(),
                &results_dir,
                quiet,
                json,
                import,
            )
        }
        Action::Full { regression } => {
            let results_dir = regression.results_root();
            let quiet = regression.quiet;
            let spec = regression.spec("full", Libc::All, &[]);
            let import = import_options(db, regression.no_import)?;
            let result = lifecycle::execute(
                &root,
                &spec,
                None,
                env::var("XTEST_PARENT_RUN_ID").ok(),
                lifecycle::ExecuteOptions {
                    results_dir: &results_dir,
                    quiet,
                    json,
                    import,
                },
            )?;
            if json {
                output::emit(&result.json_data())?;
            }
            Ok(result.exit_code())
        }
        Action::Scan {
            arch,
            shards,
            libc,
            cases,
        } => {
            let plan = shards.plan(arch, scan_selectors(cases, libc)?, None)?;
            plan.execute_with_json(&root, json)
        }
        Action::Resume { csv, arch, shards } => {
            let plan = shards.plan(arch, vec![], Some(csv))?;
            plan.execute_with_json(&root, json)
        }
        Action::Replay {
            directory,
            timeout,
            results_dir,
            input,
            verbose,
            quiet,
            no_import,
        } => {
            let (arch, libc, cases) = replay_request(&directory)?;
            let spec = RunSpec {
                mode: "runner".into(),
                invocations: vec![InvocationSpec {
                    arch,
                    libc: Some(libc),
                    cases,
                }],
                inputs: input,
                patches: Vec::new(),
                timeout: timeout.map(|value| value.get()),
                profile: None,
                timing_exclusive: false,
                verbose,
            };
            let results_dir = results_dir.unwrap_or_else(|| "/tmp/opencode".into());
            let import = import_options(db, no_import)?;
            execute_run_spec(&root, &spec, None, &results_dir, quiet, json, import)
        }
        Action::Probe {
            arch,
            source,
            libc,
            input,
            patch,
            guest,
            cflag,
            verbose,
            quiet,
        } => {
            let parent = env::var("XTEST_PARENT_RUN_ID").ok();
            let builtin = Builtin::identify(&root, &source)?;
            let unix = builtin == Some(Builtin::Unix);
            let libc = libc.unwrap_or(if unix { Libc::All } else { Libc::Musl });
            if builtin.is_some() {
                ensure!(!guest, "built-in C probes cannot run as shell scripts");
                ensure!(
                    env::var("SNAPSHOT").is_ok_and(|v| v == "y")
                        || env::var_os("SNAPSHOT").is_none(),
                    "built-in probes require SNAPSHOT=y"
                );
            }
            if unix {
                ensure!(
                    matches!(libc, Libc::All),
                    "Unix regression requires both libcs"
                );
                ensure!(
                    env::var("CI_TEST").as_deref() != Ok("y")
                        && env::var("EXTRA_DISK").unwrap_or_default().is_empty(),
                    "Unix regression requires a private replay disk and guest status"
                );
            }
            let mut options = ProbeOptions {
                source,
                guest,
                cflags: cflag,
            };
            if unix && options.cflags.is_empty() {
                options.cflags = "-std=c11 -static -O2 -Wall -Wextra -Werror -pthread"
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect();
            }
            let original = lifecycle::identity(&root, &patch)?;
            let source_hash = lifecycle::file_hash(&options.source)?;
            let mut previous = None;
            let mut limits = None;
            let mut targets = Vec::new();
            let mut overall = ExitStatus::SUCCESS;
            let mut errors = Vec::new();
            let mark_infrastructure = |overall: &mut ExitStatus| {
                overall.class = overall.class.combine(ExitClass::InfrastructureFailure);
                if overall.code == 0 {
                    overall.code = 1;
                }
            };
            for (target_arch, abi) in probe_targets(arch, libc) {
                if previous != Some(target_arch) {
                    match builtin
                        .map(|kind| kind.deadline().map(|end| (kind, end)))
                        .transpose()
                    {
                        Ok(value) => limits = value,
                        Err(error) => {
                            if json {
                                errors.push(format!("{error:#}"));
                                mark_infrastructure(&mut overall);
                                break;
                            }
                            return Err(error);
                        }
                    }
                    previous = Some(target_arch);
                }
                let stable = (|| -> Result<()> {
                    ensure!(
                        lifecycle::identity(&root, &patch)? == original
                            && lifecycle::file_hash(&options.source)? == source_hash,
                        "probe inputs changed between invocations"
                    );
                    Ok(())
                })();
                if let Err(error) = stable {
                    if json {
                        errors.push(format!("{error:#}"));
                        mark_infrastructure(&mut overall);
                        break;
                    }
                    return Err(error);
                }
                if !quiet {
                    let progress_kind = match (builtin, guest) {
                        (Some(_), _) => "内置探针",
                        (None, true) => "guest 脚本",
                        (None, false) => "自定义探针",
                    };
                    eprintln!(
                        "[{target_arch} {abi}] 开始执行{progress_kind}（{}/{}）",
                        targets.len() + 1,
                        probe_targets(arch, libc).len()
                    );
                }
                let started = std::time::Instant::now();
                let result = match lifecycle::execute_probe(
                    &root,
                    lifecycle::ProbeRun {
                        arch: target_arch,
                        libc: abi,
                        parent_run_id: parent.as_deref(),
                        limits,
                        builtin,
                        verbose,
                        quiet,
                    },
                    &options,
                    &input,
                    &patch,
                    json,
                ) {
                    Ok(result) => result,
                    Err(error) => {
                        if json {
                            errors.push(format!("{error:#}"));
                            mark_infrastructure(&mut overall);
                            break;
                        }
                        return Err(error);
                    }
                };
                let summary = presentation::render_probe_target(&result);
                if json {
                    if !quiet {
                        eprint!("{summary}");
                    }
                } else {
                    print!("{summary}");
                    let _ = io::stdout().flush();
                }
                if let Some(diagnostic) = &result.diagnostic {
                    eprintln!("{diagnostic}");
                }
                if !quiet {
                    eprintln!(
                        "[{target_arch} {abi}] 探针执行结束（退出码 {}），耗时 {}",
                        result.exit.code,
                        runtime_elapsed_text(started.elapsed())
                    );
                }
                let failed = result.exit.class != ExitClass::Success;
                overall.class = overall.class.combine(result.exit.class);
                if failed && overall.code == 0 {
                    overall.code = result.exit.code;
                }
                if failed {
                    errors.push(format!(
                        "probe {}/{} failed (exit code {})",
                        result.arch, result.libc, result.exit.code
                    ));
                }
                targets.push(result);
                if failed {
                    if json {
                        break;
                    }
                    return Ok(ExitCode::from(overall.code));
                }
            }
            let intentional_unix_failure =
                unix && env::var("UNIX_ABSTRACT_BIND_TEST_FORCE_FAILURE").as_deref() == Ok("1");
            if intentional_unix_failure {
                let message = "INTENTIONAL guest regression failure requested".to_owned();
                if json {
                    errors.push(message);
                    overall.class = overall.class.combine(ExitClass::TestFailure);
                    if overall.code == 0 {
                        overall.code = 1;
                    }
                } else {
                    return Err(anyhow::anyhow!(message));
                }
            }
            if json {
                let document = json!({
                    "mode": "probe",
                    "source": options.source.display().to_string(),
                    "guest": options.guest,
                    "cflags": options.cflags,
                    "builtin": builtin.map(Builtin::name),
                    "exit_code": overall.code,
                    "exit_class": overall.class,
                    "errors": errors,
                    "targets": targets
                        .iter()
                        .map(lifecycle::ProbeTargetResult::json_value)
                        .collect::<Vec<_>>(),
                });
                output::emit(&document)?;
                Ok(ExitCode::from(overall.code))
            } else {
                Ok(ExitCode::from(overall.code))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Cli {
        #[command(subcommand)]
        action: Action,
    }

    fn parse(args: &str) -> Action {
        Cli::try_parse_from(args.split_whitespace()).unwrap().action
    }

    fn sandbox() -> tempfile::TempDir {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        fs::create_dir_all(&target).unwrap();
        let tmp = tempfile::tempdir_in(target).unwrap();
        fs::create_dir(tmp.path().join("scripts")).unwrap();
        tmp
    }

    #[test]
    fn source_guard_includes_external_patch_bytes_and_order() -> Result<()> {
        let tmp = sandbox();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut patches = [tmp.path().join("a.patch"), tmp.path().join("b.patch")];
        fs::write(&patches[0], [0, 255])?;
        fs::write(&patches[1], [1, 255])?;
        let initial = lifecycle::identity(&root, &patches)?;
        patches.reverse();
        assert_ne!(initial, lifecycle::identity(&root, &patches)?);
        patches.reverse();
        fs::write(&patches[1], [2, 255])?;
        assert_ne!(initial, lifecycle::identity(&root, &patches)?);
        Ok(())
    }

    #[test]
    fn run_and_full_specs_preserve_order_repetitions_inputs_patches_and_timeout() {
        let Action::Run {
            regression,
            libc,
            cases,
            ..
        } = parse("xtest run all --timeout 91 --input foo --patch a --patch b A.32 x+1 A.32")
        else {
            panic!("expected run");
        };
        let spec = regression.spec("runner", libc, &cases);
        assert_eq!(spec.mode, "runner");
        assert_eq!(spec.profile, None);
        assert!(!spec.timing_exclusive);
        assert!(!spec.verbose);
        assert_eq!(spec.timeout, Some(91));
        assert_eq!(spec.inputs, [PathBuf::from("foo")]);
        assert_eq!(spec.patches, [PathBuf::from("a"), PathBuf::from("b")]);
        assert_eq!(
            spec.invocations,
            [
                InvocationSpec {
                    arch: "rv".into(),
                    libc: Some("musl".into()),
                    cases: vec!["A.32".into(), "x+1".into(), "A.32".into()],
                },
                InvocationSpec {
                    arch: "rv".into(),
                    libc: Some("glibc".into()),
                    cases: vec!["A.32".into(), "x+1".into(), "A.32".into()],
                },
                InvocationSpec {
                    arch: "la".into(),
                    libc: Some("musl".into()),
                    cases: vec!["A.32".into(), "x+1".into(), "A.32".into()],
                },
                InvocationSpec {
                    arch: "la".into(),
                    libc: Some("glibc".into()),
                    cases: vec!["A.32".into(), "x+1".into(), "A.32".into()],
                },
            ]
        );
        let Action::Full { regression } =
            parse("xtest full all --verbose --input foo --patch a --patch b")
        else {
            panic!("expected full");
        };
        let spec = regression.spec("full", Libc::All, &[]);
        assert_eq!(spec.mode, "full");
        assert!(spec.verbose);
        assert_eq!(
            spec.invocations,
            [
                InvocationSpec {
                    arch: "rv".into(),
                    libc: None,
                    cases: vec![],
                },
                InvocationSpec {
                    arch: "la".into(),
                    libc: None,
                    cases: vec![],
                },
            ]
        );
        let Action::Run { regression, .. } = parse("xtest run rv --verbose A") else {
            panic!("expected run");
        };
        assert!(regression.verbose);
        assert!(!regression.no_import);
        let Action::Run { regression, .. } = parse("xtest run rv --no-import A") else {
            panic!("expected run");
        };
        assert!(regression.no_import);
        let Action::Full { regression } = parse("xtest full rv --no-import") else {
            panic!("expected full");
        };
        assert!(regression.no_import);
        let disabled = import_options(None, true).unwrap();
        assert!(disabled.no_import && disabled.database.is_none());
        let custom = import_options(Some(PathBuf::from("custom.db")), false).unwrap();
        assert!(custom.explicit_database);
        assert_eq!(custom.database.as_deref(), Some(Path::new("custom.db")));
    }

    #[test]
    fn regression_results_dir_and_quiet_flags_parse_with_default_root() {
        let Action::Run { regression, .. } = parse("xtest run rv --results-dir custom/results A")
        else {
            panic!("expected run");
        };
        assert_eq!(regression.results_root(), PathBuf::from("custom/results"));
        assert!(!regression.quiet);

        let Action::Full { regression } =
            parse("xtest full rv --quiet --verbose --results-dir logs")
        else {
            panic!("expected full");
        };
        assert!(regression.quiet);
        assert!(regression.verbose);
        assert_eq!(regression.results_root(), PathBuf::from("logs"));
        let spec = regression.spec("full", Libc::All, &[]);
        assert!(spec.verbose);
        assert_eq!(spec.mode, "full");

        let Action::Run { regression, .. } = parse("xtest run rv A") else {
            panic!("expected run");
        };
        assert_eq!(regression.results_root(), PathBuf::from("/tmp/opencode"));
        assert!(!regression.quiet);
    }

    #[test]
    fn probe_parses_profile_flags_and_expands_arch_libc_targets() -> Result<()> {
        let source = "probe.c";
        let Action::Probe {
            arch,
            source: probe_source,
            libc,
            input,
            patch,
            guest,
            cflag,
            verbose,
            quiet,
        } = parse(
            "xtest probe all --libc all --input inc --patch a --patch b --guest --quiet --verbose --cflag \
             -std=c11 --cflag=-Werror probe.c",
        )
        else {
            panic!("expected probe");
        };
        assert!(matches!(arch, Arch::All));
        assert!(matches!(libc, Some(Libc::All)));
        assert!(guest);
        assert!(quiet);
        assert!(verbose);
        assert_eq!(probe_source, PathBuf::from(source));
        assert_eq!(input, [PathBuf::from("inc")]);
        assert_eq!(patch, [PathBuf::from("a"), PathBuf::from("b")]);
        assert_eq!(cflag, ["-std=c11", "-Werror"]);
        assert_eq!(
            probe_targets(arch, libc.unwrap()),
            [
                ("rv", "musl"),
                ("rv", "glibc"),
                ("la", "musl"),
                ("la", "glibc")
            ]
        );
        assert_eq!(probe_targets(Arch::Rv, Libc::Musl), [("rv", "musl")]);
        Ok(())
    }

    #[test]
    fn maps_scan_and_resume_options() -> Result<()> {
        let Action::Scan {
            arch,
            shards,
            libc,
            cases,
        } = parse(
            "xtest scan la --libc glibc test.64 -j1 --results-dir logs --timeout 75 --ltp-timeout \
             9 --quiet --verbose",
        )
        else {
            panic!()
        };
        let scan = shards.plan(arch, scan_selectors(cases, libc)?, None)?;
        assert_eq!(scan.arches, ["la"]);
        assert_eq!(scan.selectors, ["ltp:glibc:test.64"]);
        assert!(scan.resume.is_none());
        assert_eq!(scan.base, Path::new("logs"));
        assert_eq!(scan.script_timeout.as_secs(), 75);
        assert_eq!(scan.ltp_timeout.as_secs(), 9);
        assert!(scan.quiet);
        assert!(scan.verbose);
        assert!(scan_selectors(vec!["ltp:musl:bad/file".into()], None).is_err());
        let Action::Resume { arch, shards, csv } = parse(
            "xtest resume logs/previous/results.csv -j1 --results-dir logs --quiet --verbose",
        ) else {
            panic!()
        };
        assert!(shards.quiet);
        assert!(shards.verbose);
        let plan = shards.plan(arch, vec![], Some(csv))?;
        assert_eq!(plan.arches, ["rv", "la"]);
        assert_eq!(
            plan.resume.as_deref(),
            Some(Path::new("logs/previous/results.csv"))
        );
        assert!(plan.quiet);
        assert!(plan.verbose);
        Ok(())
    }

    fn help(name: &str) -> String {
        use clap::CommandFactory;
        let mut command = Cli::command();
        command
            .find_subcommand_mut(name)
            .unwrap()
            .render_long_help()
            .to_string()
    }

    #[test]
    fn run_and_full_help_documents_exit_code_and_shortest_loop_contract() {
        for name in ["run", "full"] {
            let help = help(name);
            assert!(help.contains("退出码"), "{name}: {help}");
            assert!(help.contains("exit_class"), "{name}: {help}");
            assert!(
                help.contains("passing/skipped/partial_skip"),
                "{name}: {help}"
            );
            assert!(
                help.contains("failed/timeout/warning/no_assertions/cleanup_unknown/conflict"),
                "{name}: {help}"
            );
            assert!(help.contains("complete"), "{name}: {help}");
            for flag in [
                "--results-dir",
                "--quiet",
                "--verbose",
                "--no-import",
                "--db",
                "--json",
            ] {
                assert!(help.contains(flag), "{name} missing {flag}: {help}");
            }
            assert!(help.contains("进度"), "{name}: {help}");
            assert!(help.contains("/tmp/opencode"), "{name}: {help}");
            assert!(help.contains("示例："), "{name}: {help}");
            assert!(help.contains("docs_cn/testing/README.md"), "{name}: {help}");
            assert!(!help.contains("schema_version"), "{name}: {help}");
        }
        let run_help = help("run");
        assert!(run_help.contains("预检"), "{run_help}");
        assert!(run_help.contains("--plan"), "{run_help}");
        assert!(run_help.contains("--recover"), "{run_help}");
        assert!(run_help.contains("--libc"), "{run_help}");
        let full_help = help("full");
        assert!(
            full_help.contains("不执行 `run` 的 LTP 文件名预检"),
            "{full_help}"
        );
        assert!(!full_help.contains("--plan"), "{full_help}");
        assert!(!full_help.contains("--recover"), "{full_help}");
    }

    #[test]
    fn scan_resume_and_probe_help_points_to_readme_without_duplicating_schema() {
        for (name, needles) in [
            (
                "scan",
                &[
                    "--json",
                    "--jobs",
                    "--timeout",
                    "--ltp-timeout",
                    "--results-dir",
                    "--libc",
                    "--quiet",
                    "--verbose",
                    "SNAPSHOT=y",
                    "证据目录：",
                    "心跳",
                    "exit_class",
                ][..],
            ),
            (
                "resume",
                &[
                    "--json",
                    "--arch",
                    "--jobs",
                    "--results-dir",
                    "--quiet",
                    "--verbose",
                    "manifest.json",
                    "results.csv",
                    "SNAPSHOT=y",
                    "no_unfinished_shards",
                    "证据目录：",
                    "exit_class",
                ][..],
            ),
            (
                "probe",
                &[
                    "--json",
                    "--guest",
                    "--cflag",
                    "--libc",
                    "--quiet",
                    "--verbose",
                    "内置",
                    "编译",
                    "断言",
                    "退出非零",
                    "证据目录：",
                    "心跳",
                    "XTEST_HEARTBEAT_INTERVAL_SECS",
                    "exit_class",
                ][..],
            ),
        ] {
            let help = help(name);
            for needle in needles {
                assert!(
                    help.contains(needle),
                    "{name} help missing `{needle}`: {help}"
                );
            }
            assert!(help.contains("docs_cn/testing/README.md"), "{name}: {help}");
            assert!(help.contains("示例："), "{name}: {help}");
            assert!(help.contains("stderr"), "{name}: {help}");
            assert!(!help.contains("schema_version"), "{name}: {help}");
        }
    }

    #[test]
    fn rejects_invalid_arguments_before_launch() {
        for args in [
            "xtest scan rv -j0",
            "xtest scan all -j65",
            "xtest scan rv --libc musl",
            "xtest run rv",
            "xtest run rv ../case",
            "xtest run rv --issue 157",
            "xtest full la --timeout 0",
        ] {
            assert!(
                Cli::try_parse_from(args.split_whitespace()).is_err(),
                "{args}"
            );
        }
    }
}
