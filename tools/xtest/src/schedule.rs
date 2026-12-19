use std::{env, num::NonZeroU32, path::PathBuf, process::ExitCode};

use anyhow::{Result, ensure};
use clap::{Args, Subcommand, ValueEnum};

use crate::{
    campaign::Campaign,
    lifecycle::{self, InvocationSpec, ProbeOptions, RunSpec},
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
    arch: Arch,
    /// Seconds per invocation (FULL_TIMEOUT).
    #[arg(long)]
    timeout: Option<NonZeroU32>,
    #[arg(long)]
    input: Vec<PathBuf>,
    #[arg(long)]
    patch: Vec<PathBuf>,
}

#[derive(Args)]
pub struct Shards {
    #[arg(long)]
    input: Vec<PathBuf>,
    #[arg(short = 'j', long, default_value_t = 8, value_parser = clap::value_parser!(u8).range(1..=64))]
    jobs: u8,
    #[arg(long)]
    results_dir: Option<PathBuf>,
    /// Seconds per script (TEST_TIMEOUT).
    #[arg(long)]
    timeout: Option<NonZeroU32>,
    /// Seconds per LTP batch (TEST_LTP_TIMEOUT).
    #[arg(long)]
    ltp_timeout: Option<NonZeroU32>,
}

#[derive(Subcommand)]
pub enum Action {
    /// Rebuild request coverage and attempt history directly from a campaign directory.
    Campaign { directory: PathBuf },
    /// 通过私有辅助盘运行 C 或 shell 探针
    Probe {
        arch: Arch,
        source: PathBuf,
        #[arg(long)]
        input: Vec<PathBuf>,
        #[arg(long)]
        patch: Vec<PathBuf>,
        /// Defaults to both libcs for the Unix regression and musl otherwise.
        #[arg(long)]
        libc: Option<Libc>,
        /// Treat source as a guest shell script even when its suffix is `.c`.
        #[arg(long)]
        guest: bool,
        /// Compiler arguments for an archived C probe.
        #[arg(long = "cflag", allow_hyphen_values = true)]
        cflag: Vec<String>,
    },
    /// Replay exact LTP filenames in order in one guest per arch/libc.
    Run {
        #[command(flatten)]
        regression: Regression,
        #[arg(long, default_value = "all")]
        libc: Libc,
        /// Repeat the original request, dispatching only its unstarted suffixes.
        #[arg(long)]
        recover: Option<PathBuf>,
        #[arg(required = true, value_parser = filename)]
        cases: Vec<String>,
    },
    /// Run the unfiltered workflow, including both libcs.
    Full {
        #[command(flatten)]
        regression: Regression,
    },
    /// Discover shards, or select LTP filenames or explicit shard selectors.
    Scan {
        arch: Arch,
        #[command(flatten)]
        shards: Shards,
        #[arg(long, requires = "cases")]
        libc: Option<Libc>,
        cases: Vec<String>,
    },
    /// Recover unstarted shards from a results CSV under the results directory.
    Resume {
        csv: PathBuf,
        #[arg(long, default_value = "all")]
        arch: Arch,
        #[command(flatten)]
        shards: Shards,
    },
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

pub fn execute(action: Action) -> Result<ExitCode> {
    let root = env::current_dir()?;
    ensure!(
        root.join("scripts/full_run.py").is_file(),
        "run xtest from the repository root"
    );
    match action {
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
        } => lifecycle::execute(
            &root,
            &regression.spec("runner", libc, cases),
            recover.as_deref(),
            env::var("XTEST_PARENT_RUN_ID").ok(),
        ),
        Action::Full { regression } => lifecycle::execute(
            &root,
            &regression.spec("full", Libc::All, &[]),
            None,
            env::var("XTEST_PARENT_RUN_ID").ok(),
        ),
        Action::Scan {
            arch,
            shards,
            libc,
            cases,
        } => shards
            .plan(arch, scan_selectors(cases, libc)?, None)?
            .execute(&root),
        Action::Resume { csv, arch, shards } => {
            shards.plan(arch, vec![], Some(csv))?.execute(&root)
        }
        Action::Probe {
            arch,
            source,
            libc,
            input,
            patch,
            guest,
            cflag,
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
            for (target_arch, abi) in probe_targets(arch, libc) {
                if previous != Some(target_arch) {
                    limits = builtin
                        .map(|kind| kind.deadline().map(|end| (kind, end)))
                        .transpose()?;
                    previous = Some(target_arch);
                }
                ensure!(
                    lifecycle::identity(&root, &patch)? == original
                        && lifecycle::file_hash(&options.source)? == source_hash,
                    "probe inputs changed between invocations"
                );
                let code = lifecycle::execute_probe(
                    &root,
                    lifecycle::ProbeRun {
                        arch: target_arch,
                        libc: abi,
                        parent_run_id: parent.as_deref(),
                        limits,
                    },
                    &options,
                    &input,
                    &patch,
                )?;
                if code != ExitCode::SUCCESS {
                    return Ok(code);
                }
            }
            ensure!(
                !unix || env::var("UNIX_ABSTRACT_BIND_TEST_FORCE_FAILURE").as_deref() != Ok("1"),
                "INTENTIONAL guest regression failure requested"
            );
            Ok(ExitCode::SUCCESS)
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
        let Action::Full { regression } = parse("xtest full all --input foo --patch a --patch b")
        else {
            panic!("expected full");
        };
        let spec = regression.spec("full", Libc::All, &[]);
        assert_eq!(spec.mode, "full");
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
        } = parse(
            "xtest probe all --libc all --input inc --patch a --patch b --guest --cflag \
             -std=c11 --cflag=-Werror probe.c",
        )
        else {
            panic!("expected probe");
        };
        assert!(matches!(arch, Arch::All));
        assert!(matches!(libc, Some(Libc::All)));
        assert!(guest);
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
             9",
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
        assert!(scan_selectors(vec!["ltp:musl:bad/file".into()], None).is_err());
        let Action::Resume { arch, shards, csv } =
            parse("xtest resume logs/previous/results.csv -j1 --results-dir logs")
        else {
            panic!()
        };
        let plan = shards.plan(arch, vec![], Some(csv))?;
        assert_eq!(plan.arches, ["rv", "la"]);
        assert_eq!(
            plan.resume.as_deref(),
            Some(Path::new("logs/previous/results.csv"))
        );
        Ok(())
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
