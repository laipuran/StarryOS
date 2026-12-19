use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::{Command, ExitCode},
};

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use xtest::{
    import,
    model::Run,
    query::{self, Listing},
    store::{RULES, Store},
};

#[derive(Parser)]
#[command(about = "StarryOS 回归、探针与竞赛清单工作流")]
struct Cli {
    #[arg(long, global = true)]
    db: Option<PathBuf>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(flatten)]
    Execute(xtest::schedule::Action),
    /// 导入一轮或多轮证据，原件保留在原目录
    Import {
        #[arg(required = true)]
        directories: Vec<PathBuf>,
    },
    /// 显示单轮的实际断言和日志行
    Report { id: String },
    /// 查询完整文件名的历次尝试
    History { name: String },
    /// 查询指定源码版本的四组合结果
    Status {
        #[arg(long)]
        rev: String,
    },
    /// 比较两个版本
    Diff { base: String, target: String },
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

fn default_db() -> Result<PathBuf> {
    let root = env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .context("请用 --db 指定索引路径")?;
    let git = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()?;
    ensure!(
        git.status.success(),
        "请在目标仓库内运行，或用 --db 指定索引路径"
    );
    let id = format!("{:x}", Sha256::digest(git.stdout));
    Ok(root.join("starryos/xtest").join(id).join("results.sqlite3"))
}

fn report(run: &Run, json: bool) -> Result<()> {
    if json {
        let mut record = serde_json::to_value(run)?;
        for (index, a) in run.attempts.iter().enumerate() {
            record["attempts"][index]["outcome"] = a.outcome().into();
        }
        emit(&record)?;
    } else {
        let mut out = io::stdout().lock();
        writeln!(
            out,
            "{} {} revision={} complete={} {}",
            run.id,
            run.mode,
            run.revision.as_deref().unwrap_or("unknown"),
            run.complete.map_or("unknown".into(), |v| v.to_string()),
            run.directory
        )?;
        if let Some(groups) = run.summary["ltp"].as_object() {
            for (libc, group) in groups {
                if let (Some(expected), Some(started), Some(statuses)) = (
                    group["expected"].as_u64(),
                    group["started"].as_u64(),
                    group["statuses"].as_u64(),
                ) {
                    writeln!(
                        out,
                        "{libc} expected={expected} started={started} statuses={statuses} \
                         incomplete={} not_started={}",
                        started.saturating_sub(statuses),
                        expected.saturating_sub(started)
                    )?;
                }
            }
        }
        for error in &run.errors {
            writeln!(out, "! {error}")?;
        }
        for a in &run.attempts {
            write!(
                out,
                "{} {} {} {} exit={}",
                a.arch,
                a.libc,
                a.name,
                a.outcome(),
                a.exit.map_or("-".into(), |v| v.to_string())
            )?;
            for (kind, lines) in &a.assertions {
                write!(out, " {kind}={}", lines.len())?;
            }
            writeln!(
                out,
                " {}:{}–{} {}",
                a.log,
                a.start.map_or("-".into(), |n| n.to_string()),
                a.end.map_or("-".into(), |n| n.to_string()),
                a.errors.join("; ")
            )?;
        }
    }
    Ok(())
}

fn emit(data: &Value) -> Result<()> {
    writeln!(
        io::stdout().lock(),
        "{}",
        serde_json::to_string(&json!({"schema_version":1,"rules":RULES,"data":data}))?
    )?;
    Ok(())
}

async fn execute(cli: Cli) -> Result<ExitCode> {
    if let Action::Execute(action) = cli.command {
        if matches!(action, xtest::schedule::Action::Campaign { .. }) {
            return xtest::schedule::execute(action);
        }
        let root = env::current_dir()?;
        let name = env::args().nth(1).unwrap_or_else(|| "xtest".into());
        let lock = xtest::task_lock::TaskLock::acquire(&root, &name)?;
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
        let result = xtest::schedule::execute(action);
        drop(lock);
        return result;
    }
    let path = match cli.db {
        Some(p) => p,
        None => default_db()?,
    };
    let mut db = Store::open(&path).await?;
    let value = match cli.command {
        Action::Execute(_) => unreachable!(),
        Action::Import { directories } => {
            let mut results = vec![];
            let mut failed = false;
            for path in directories {
                let load = async {
                    let run = import::load(&path.canonicalize()?)?;
                    db.put(&run).await
                }
                .await;
                match load {
                    Ok(id) => {
                        if !cli.json {
                            writeln!(io::stdout().lock(), "{id}\t{}", path.display())?;
                        }
                        results.push(json!({"path":path,"id":id}));
                    }
                    Err(error) => {
                        failed = true;
                        eprintln!("{}: {error:#}", path.display());
                        results.push(json!({"path":path,"error":format!("{error:#}")}));
                    }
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
            let runs = db.read(Some(&id), None).await?;
            report(runs.first().context("找不到该运行标识")?, cli.json)?;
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

fn main() -> ExitCode {
    let cli = Cli::parse();
    match tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(anyhow::Error::from)
        .and_then(|rt| rt.block_on(execute(cli)))
    {
        Ok(code) => code,
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::from(3)
        }
    }
}
