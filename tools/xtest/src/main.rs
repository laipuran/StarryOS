use std::{
    env,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use xtest::{
    campaign::{AttemptDirectory, Campaign},
    import,
    model::Run,
    output::{self, emit},
    presentation,
    query::{self, Listing},
    store::{Store, default_db},
};

mod verify;

#[derive(Parser)]
#[command(
    about = "StarryOS 回归、探针与竞赛清单工作流",
    long_about = "StarryOS 宿主 Rust CLI：在固定容器和公开盘快照中执行 run/full/scan/resume/probe，并把证据导入/查询到本地索引。日常入口是仓库根目录的 `just xtest ...`；直接构建的二进制参数相同，自动打印的查询命令以 `xtest` 开头。",
    after_help = "示例：\n  just xtest run all --libc both ppoll01 epoll_create02\n  just xtest report <运行 ID>\n  just xtest verify /tmp/opencode/campaign-<id>/<run-id>\n  just xtest replay /tmp/opencode/campaign-<id>/<run-id>\n  just xtest --json run rv --libc musl ppoll01 | jq -r '.data.attempts[].cases[] | [.name, .outcome] | @tsv'\n  just xtest probe rv tests/probes/pipe-atomicity.c\n  just xtest scan rv --results-dir /tmp/opencode/shards ltp-batch:musl:open10,openat01\n\n日常最短闭环、参数语义、退出码、exit_class 与 JSON 字段见 docs_cn/testing/README.md。"
)]
struct Cli {
    /// 使用指定 SQLite 索引路径（默认按 Git 公共目录存放在 XDG 状态目录）；run/full 自动导入、查询命令与打印的 report 命令需保持一致。
    #[arg(long, global = true)]
    db: Option<PathBuf>,
    /// 只向 stdout 输出一个 JSON 信封文档；执行类命令的进度、错误、人类摘要和 --verbose 日志写 stderr。
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(flatten)]
    Execute(xtest::schedule::Action),
    /// 导入证据目录或 Campaign 根目录到索引，原件保留在原位置
    #[command(
        after_help = "示例：\n  just xtest import /tmp/opencode/campaign-<id>\n  just xtest --db /tmp/opencode/xtest.sqlite3 import /tmp/opencode/campaign-<id>\n\n`--json` 的 data 为导入结果数组，失败项逐项给出错误。完整说明见 docs_cn/testing/README.md。"
    )]
    Import {
        /// 证据目录或 Campaign 根目录，可传多个；Campaign 按 attempt 顺序逐个导入。
        #[arg(required = true)]
        directories: Vec<PathBuf>,
    },
    /// 显示单轮、单个证据目录或 Campaign 根目录的自然语言断言结果和原始日志行
    #[command(
        after_help = "示例：\n  just xtest report <运行 ID>\n  just xtest report /tmp/opencode/campaign-<id>\n  just xtest report /tmp/opencode/campaign-<id>/<run-id>\n  just xtest --json report <运行 ID> | jq -r '.data | [.id, .complete] | @tsv'\n\n单个 attempt 证据目录直接从原件读取，不要求也不创建数据库；运行 ID 与 Campaign 根目录通过索引查询，Campaign 根目录需先导入其 attempt。查询成功可包含失败项。完整说明见 docs_cn/testing/README.md。"
    )]
    Report {
        /// 运行 ID、已导入的 Campaign 根目录或单个 attempt 证据目录。
        id: String,
    },
    /// 只读校验单个 attempt 或 Campaign 目录的归档证据
    #[command(
        after_help = "示例：\n  just xtest verify /tmp/opencode/campaign-<id>\n  just xtest verify /tmp/opencode/campaign-<id>/<run-id>\n  just xtest --json verify /tmp/opencode/campaign-<id> | jq -r '.data | [.verdict, .exit_code] | @tsv'\n\n只读取归档原件，不打开或创建数据库；仅校验归档证据与清单记录摘要，不重新校验现存 ELF、测试盘、Runner 二进制或 QEMU 环境。判定 pass 退出 0，fail 退出 2，conflict/incomplete 及无效输入退出 1。完整说明见 docs_cn/testing/README.md。"
    )]
    Verify {
        /// 单个 attempt 证据目录或 Campaign 根目录。
        directory: PathBuf,
    },
    /// 查询完整文件名的历次尝试
    #[command(
        after_help = "示例：\n  just xtest history timerfd02\n  just xtest --json history timerfd02\n\n完整说明见 docs_cn/testing/README.md。"
    )]
    History {
        /// 完整 LTP 文件名（区分大小写）。
        name: String,
    },
    /// 查询指定源码版本的四组合结果
    #[command(
        after_help = "示例：\n  just xtest status --rev HEAD\n  just xtest --json status --rev HEAD\n\n完整说明见 docs_cn/testing/README.md。"
    )]
    Status {
        /// 目标 Git 提交或引用（如 HEAD）。
        #[arg(long)]
        rev: String,
    },
    /// 比较两个 Git 版本之间的测试结果
    #[command(
        after_help = "示例：\n  just xtest diff 5ad66eaa 4c14b46d\n  just xtest --json diff 5ad66eaa 4c14b46d\n\n完整说明见 docs_cn/testing/README.md。"
    )]
    Diff {
        /// 基线 Git 提交或引用。
        base: String,
        /// 目标 Git 提交或引用。
        target: String,
    },
    /// 检查指定版本的竞赛清单
    Contest {
        #[command(subcommand)]
        command: Contest,
    },
}

#[derive(Subcommand)]
enum Contest {
    #[command(flatten)]
    Plan(xtest::contest::Action),
    Candidates {
        #[arg(long)]
        rev: String,
        #[arg(long)]
        explain: bool,
    },
}

fn report_record(run: &Run) -> Result<Value> {
    let mut record = serde_json::to_value(run)?;
    for (index, a) in run.attempts.iter().enumerate() {
        record["attempts"][index]["outcome"] = a.outcome().into();
    }
    Ok(record)
}

fn report(run: &Run, json: bool) -> Result<()> {
    if json {
        emit(&report_record(run)?)?;
    } else {
        let mut out = io::stdout().lock();
        write!(out, "{}", presentation::render_run(run))?;
        out.flush()?;
    }
    Ok(())
}

fn report_campaign(
    directory: &Path,
    campaign: &Campaign,
    runs: &[(AttemptDirectory, Run)],
    json: bool,
) -> Result<()> {
    if json {
        let attempts = runs
            .iter()
            .map(|(attempt, run)| {
                Ok(json!({
                    "number": attempt.number,
                    "path": attempt.path.display().to_string(),
                    "run": report_record(run)?,
                }))
            })
            .collect::<Result<Vec<_>>>()?;
        emit(&json!({
            "directory": directory.display().to_string(),
            "campaign_id": campaign.id,
            "plan_id": campaign.plan_id,
            "attempts": attempts,
        }))?;
    } else {
        let mut out = io::stdout().lock();
        for (_, run) in runs {
            write!(out, "{}", presentation::render_run(run))?;
        }
    }
    Ok(())
}

async fn import_one(
    display_path: &Path,
    load_path: &Path,
    db: &mut Store,
    json: bool,
    results: &mut Vec<Value>,
    failed: &mut bool,
) -> Result<()> {
    let result = async {
        let run = import::load(load_path)?;
        db.put(&run).await
    }
    .await;
    match result {
        Ok(id) => {
            if !json {
                writeln!(io::stdout().lock(), "{id}\t{}", display_path.display())?;
            }
            results.push(json!({"path": display_path, "id": id}));
        }
        Err(error) => {
            *failed = true;
            eprintln!("{}: {error:#}", display_path.display());
            results.push(json!({"path": display_path, "error": format!("{error:#}")}));
        }
    }
    Ok(())
}

async fn execute(cli: Cli) -> Result<ExitCode> {
    if let Action::Execute(action) = cli.command {
        if matches!(&action, xtest::schedule::Action::Campaign { .. }) {
            return xtest::schedule::execute(action, None, false);
        }
        let json_execution = cli.json
            && matches!(
                &action,
                xtest::schedule::Action::Run { .. }
                    | xtest::schedule::Action::Full { .. }
                    | xtest::schedule::Action::Prefix { .. }
                    | xtest::schedule::Action::Scan { .. }
                    | xtest::schedule::Action::Resume { .. }
                    | xtest::schedule::Action::Replay { .. }
                    | xtest::schedule::Action::Probe { .. }
            );
        let error_mode = match &action {
            xtest::schedule::Action::Run { .. } => Some("runner"),
            xtest::schedule::Action::Full { .. } => Some("full"),
            xtest::schedule::Action::Prefix { .. } => Some("prefix"),
            xtest::schedule::Action::Scan { .. } => Some("scan"),
            xtest::schedule::Action::Resume { .. } => Some("resume"),
            xtest::schedule::Action::Replay { .. } => Some("replay"),
            xtest::schedule::Action::Probe { .. } => Some("probe"),
            _ => None,
        };
        let root = env::current_dir()?;
        let name = env::args().nth(1).unwrap_or_else(|| "xtest".into());
        let lock = match xtest::task_lock::TaskLock::acquire(&root, &name) {
            Ok(lock) => lock,
            Err(error) => {
                if !json_execution {
                    return Err(error);
                }
                eprintln!("{error:#}");
                let message = format!("{error:#}");
                let data = output::schedule_failure(error_mode, &[message]);
                if let Err(emit_error) = emit(&data) {
                    if output::is_broken_pipe(&emit_error) {
                        return Ok(ExitCode::SUCCESS);
                    }
                    eprintln!("无法输出 JSON 错误：{emit_error:#}");
                }
                return Ok(ExitCode::from(1));
            }
        };
        // The CLI is single-threaded at this point. Subprocesses use these
        // variables to join the same task lease and derive campaign identity.
        unsafe {
            if env::var_os("XTEST_TASK").as_deref()
                != Some(std::ffi::OsStr::new(lock.token.as_str()))
            {
                env::set_var("XTEST_TASK", &lock.token);
            }
            if env::var_os("XTEST_PARENT_RUN_ID").is_none() {
                let parent = std::fs::read_to_string("/proc/sys/kernel/random/uuid")?;
                env::set_var("XTEST_PARENT_RUN_ID", parent.trim().replace('-', ""));
            }
        }
        let result = xtest::schedule::execute(action, cli.db.clone(), json_execution);
        drop(lock);
        return match result {
            Ok(code) => Ok(code),
            Err(error) => {
                eprintln!("{error:#}");
                if json_execution {
                    let message = format!("{error:#}");
                    let data = output::schedule_failure(error_mode, &[message]);
                    if let Err(emit_error) = emit(&data) {
                        if output::is_broken_pipe(&emit_error) {
                            return Ok(ExitCode::SUCCESS);
                        }
                        eprintln!("无法输出 JSON 错误：{emit_error:#}");
                    }
                }
                Ok(ExitCode::from(1))
            }
        };
    }
    if let Action::Verify { directory } = cli.command {
        let result = verify::verify(&directory);
        if cli.json {
            emit(&result.data())?;
        } else {
            let mut out = io::stdout().lock();
            write!(out, "{}", result.human())?;
            out.flush()?;
        }
        return Ok(result.exit_code());
    }
    // A single attempt evidence directory is reported straight from the
    // archived originals; dispatch before opening (or even resolving) a Store
    // so the database is neither required nor created.
    if let Action::Report { id } = &cli.command {
        let candidate = PathBuf::from(id);
        if candidate.try_exists()? {
            ensure!(
                candidate.is_dir(),
                "不是证据目录或 Campaign 目录：{}",
                candidate.display()
            );
            let directory = candidate.canonicalize()?;
            if !directory.join("campaign.json").try_exists()? {
                let run = import::load(&directory).with_context(|| {
                    format!(
                        "无效的证据目录（不是 Campaign 根目录或缺少有效证据）：{}",
                        directory.display()
                    )
                })?;
                report(&run, cli.json)?;
                return Ok(ExitCode::SUCCESS);
            }
        } else if looks_like_path(id) {
            anyhow::bail!("证据目录不存在：{}", candidate.display());
        }
    }
    let explicit_db = cli.db.is_some();
    let db_path = match cli.db {
        Some(p) => p,
        None => default_db()?,
    };
    let db_hint = explicit_db.then_some(db_path.as_path());
    let mut db = Store::open(&db_path).await?;
    let value = match cli.command {
        Action::Execute(_) => unreachable!(),
        Action::Verify { .. } => unreachable!(),
        Action::Import { directories } => {
            let mut results = vec![];
            let mut failed = false;
            for path in directories {
                let canonical = match path.canonicalize() {
                    Ok(canonical) => canonical,
                    Err(error) => {
                        failed = true;
                        eprintln!("{}: {error:#}", path.display());
                        results.push(json!({"path": path, "error": format!("{error:#}")}));
                        continue;
                    }
                };
                let campaign = if canonical.join("campaign.json").try_exists()? {
                    match Campaign::open(&canonical) {
                        Ok(campaign) => Some(campaign),
                        Err(error) => {
                            failed = true;
                            let message = format!("无效的 Campaign 目录：{error:#}");
                            eprintln!("{}: {message}", path.display());
                            results.push(json!({"path": path, "error": message}));
                            continue;
                        }
                    }
                } else {
                    None
                };
                if let Some(campaign) = campaign {
                    let attempts = match campaign.attempt_directories(&canonical) {
                        Ok(attempts) => attempts,
                        Err(error) => {
                            failed = true;
                            eprintln!("{}: {error:#}", path.display());
                            results.push(json!({"path": path, "error": format!("{error:#}")}));
                            continue;
                        }
                    };
                    if attempts.is_empty() {
                        failed = true;
                        let message = "Campaign 目录不包含任何 attempt".to_owned();
                        eprintln!("{}: {message}", path.display());
                        results.push(json!({"path": path, "error": message}));
                        continue;
                    }
                    for attempt in attempts {
                        import_one(
                            &attempt.path,
                            &attempt.path,
                            &mut db,
                            cli.json,
                            &mut results,
                            &mut failed,
                        )
                        .await?;
                    }
                } else {
                    import_one(
                        &path,
                        &canonical,
                        &mut db,
                        cli.json,
                        &mut results,
                        &mut failed,
                    )
                    .await?;
                }
            }
            if cli.json {
                emit(&Value::Array(results))?;
            }
            return Ok(if failed {
                ExitCode::from(3)
            } else {
                ExitCode::SUCCESS
            });
        }
        Action::Report { id } => {
            let candidate = PathBuf::from(&id);
            if candidate.try_exists()? {
                ensure!(
                    candidate.is_dir(),
                    "不是 Campaign 目录：{}",
                    candidate.display()
                );
                let directory = candidate.canonicalize()?;
                ensure!(
                    directory.join("campaign.json").try_exists()?,
                    "目录不是 Campaign 根目录（缺少 campaign.json）：{}",
                    directory.display()
                );
                let campaign = Campaign::open(&directory)
                    .with_context(|| format!("无效的 Campaign 目录：{}", directory.display()))?;
                let attempts = campaign.attempt_directories(&directory)?;
                ensure!(
                    !attempts.is_empty(),
                    "Campaign 目录不包含任何 attempt：{}",
                    directory.display()
                );
                let mut runs = Vec::new();
                for attempt in attempts {
                    ensure!(
                        !attempt.run_id.is_empty(),
                        "Campaign attempt {} 缺少运行标识",
                        attempt.number
                    );
                    let run = db
                        .read(Some(&attempt.run_id), None)
                        .await?
                        .into_iter()
                        .next()
                        .with_context(|| {
                            format!(
                                "Campaign attempt {} 的运行 {} 尚未导入；请先执行 `{}`",
                                attempt.number,
                                attempt.run_id,
                                presentation::import_command(&directory, db_hint)
                            )
                        })?;
                    runs.push((attempt, run));
                }
                report_campaign(&directory, &campaign, &runs, cli.json)?;
                return Ok(ExitCode::SUCCESS);
            }
            let runs = db.read(Some(&id), None).await?;
            report(
                runs.first()
                    .with_context(|| format!("找不到该运行标识：{id}"))?,
                cli.json,
            )?;
            return Ok(ExitCode::SUCCESS);
        }
        Action::History { name } => query::history(&db.read(None, Some(&name)).await?, &name),
        Action::Status { rev } => query::status(&mut db, &rev, Listing::Status, cli.json).await?,
        Action::Diff { base, target } => query::diff(&mut db, &base, &target).await?,
        Action::Contest {
            command: Contest::Candidates { rev, explain },
        } => {
            let listing = if explain {
                Listing::Explain
            } else {
                Listing::Candidates
            };
            query::status(&mut db, &rev, listing, cli.json).await?
        }
        Action::Contest {
            command: Contest::Plan(action),
        } => {
            let v = xtest::contest::execute(action, &mut db).await?;
            if cli.json {
                emit(&v)?;
            } else {
                match v["action"].as_str().unwrap_or("plan") {
                    "plan" => writeln!(
                        io::stdout().lock(),
                        "计划 {}\n{}\n阻止原因：{}",
                        v["plan_id"].as_str().unwrap_or_default(),
                        v["diff"].as_str().unwrap_or_default(),
                        v["blockers"]
                    )?,
                    "compare" => writeln!(
                        io::stdout().lock(),
                        "动作 compare\n计划 {}\n验证：{}\n报告：{}\n阻止原因：{}",
                        v["plan_id"].as_str().unwrap_or_default(),
                        v["verified"],
                        v["serial_report"].as_str().unwrap_or_default(),
                        v["blockers"]
                    )?,
                    "verify" => writeln!(
                        io::stdout().lock(),
                        "动作 verify\n计划 {}\n验证：{}\n阻止原因：{}",
                        v["plan_id"].as_str().unwrap_or_default(),
                        v["verified"],
                        v["blockers"]
                    )?,
                    _ => writeln!(
                        io::stdout().lock(),
                        "动作 apply\n计划 {}\n验证：{} 写入：{}\n阻止原因：{}",
                        v["plan_id"].as_str().unwrap_or_default(),
                        v["verified"],
                        v["written"],
                        v["blockers"]
                    )?,
                }
            }
            return Ok(if v["gate_failed"] == true {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            });
        }
    };
    if cli.json {
        emit(&value)?;
    } else {
        writeln!(io::stdout().lock(), "{}", query::render(&value))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn looks_like_path(value: &str) -> bool {
    Path::new(value).components().count() > 1 || value.ends_with(std::path::MAIN_SEPARATOR)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(anyhow::Error::from)
        .and_then(|rt| rt.block_on(execute(cli)))
    {
        Ok(code) => code,
        Err(error) if output::is_broken_pipe(&error) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn top_level_help_shows_shortest_loop_and_readme_pointer() {
        let help = Cli::command().render_long_help().to_string();
        for needle in [
            "StarryOS",
            "示例：",
            "just xtest run all --libc both ppoll01 epoll_create02",
            "just xtest report <运行 ID>",
            "docs_cn/testing/README.md",
            "--db",
            "--json",
            "stderr",
            "exit_class",
        ] {
            assert!(help.contains(needle), "help missing `{needle}`: {help}");
        }
        assert!(!help.contains("schema_version"), "{help}");
        let mut command = Cli::command();
        for name in ["import", "report", "history", "status", "diff"] {
            let sub = command
                .find_subcommand_mut(name)
                .unwrap()
                .render_long_help()
                .to_string();
            assert!(sub.contains("示例："), "{name}: {sub}");
            assert!(sub.contains("docs_cn/testing/README.md"), "{name}: {sub}");
        }
    }
}
