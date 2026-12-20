use std::{
    env,
    fmt::Write as _,
    fs::{self, File},
    io::Write as _,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::Result;
use serde::Serialize;

pub(super) const TIMING_FILE: &str = "timings.json";
const TIMING_ENV: &str = "XTEST_TIMING";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TimingPhase {
    #[default]
    Preflight,
    Prepare,
    DiskDigest,
    PreLaunch,
    Execute,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(super) struct TimingEvent {
    phase: TimingPhase,
    seconds: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    stage: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invocation: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    arch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    libc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cached: Option<bool>,
}

impl TimingEvent {
    pub(super) fn new(phase: TimingPhase, elapsed: Duration) -> Self {
        Self {
            phase,
            seconds: elapsed.as_secs_f64(),
            ..Self::default()
        }
    }

    pub(super) fn stage(mut self, stage: &'static str) -> Self {
        self.stage = Some(stage);
        self
    }

    pub(super) fn target(mut self, invocation: usize, arch: &str, libc: Option<&str>) -> Self {
        self.invocation = Some(invocation);
        self.arch = Some(arch.to_owned());
        self.libc = libc.map(str::to_owned);
        self
    }

    pub(super) fn group(mut self, group: usize) -> Self {
        self.group = Some(group);
        self
    }

    pub(super) fn disk(
        mut self,
        stage: &'static str,
        arch: &str,
        bytes: u64,
        cached: bool,
    ) -> Self {
        self.stage = Some(stage);
        self.arch = Some(arch.to_owned());
        self.bytes = Some(bytes);
        self.cached = Some(cached);
        self
    }
}

#[derive(Default, Serialize)]
struct PhaseSummary {
    seconds: f64,
    count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_hits: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    full_hashes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hashed_bytes: Option<u64>,
}

#[derive(Serialize)]
struct TimingPhases {
    preflight: PhaseSummary,
    prepare: PhaseSummary,
    disk_digest: PhaseSummary,
    pre_launch: PhaseSummary,
    execute: PhaseSummary,
}

impl Default for TimingPhases {
    fn default() -> Self {
        Self {
            preflight: PhaseSummary::default(),
            prepare: PhaseSummary::default(),
            disk_digest: PhaseSummary {
                cache_hits: Some(0),
                full_hashes: Some(0),
                hashed_bytes: Some(0),
                ..Default::default()
            },
            pre_launch: PhaseSummary::default(),
            execute: PhaseSummary::default(),
        }
    }
}

#[derive(Default)]
pub(super) struct Timings {
    phases: TimingPhases,
    events: Vec<TimingEvent>,
}

impl Timings {
    pub(super) fn push(&mut self, event: TimingEvent) {
        let summary = match event.phase {
            TimingPhase::Preflight => &mut self.phases.preflight,
            TimingPhase::Prepare => &mut self.phases.prepare,
            TimingPhase::DiskDigest => &mut self.phases.disk_digest,
            TimingPhase::PreLaunch => &mut self.phases.pre_launch,
            TimingPhase::Execute => &mut self.phases.execute,
        };
        summary.seconds += event.seconds;
        summary.count += 1;
        if event.phase == TimingPhase::DiskDigest {
            match event.cached {
                Some(true) => *summary.cache_hits.as_mut().unwrap() += 1,
                _ => {
                    *summary.full_hashes.as_mut().unwrap() += 1;
                    *summary.hashed_bytes.as_mut().unwrap() += event.bytes.unwrap_or(0);
                }
            }
        }
        self.events.push(event);
    }

    fn enabled() -> bool {
        env::var(TIMING_ENV)
            .is_ok_and(|value| !matches!(value.as_str(), "" | "0" | "false" | "off"))
    }

    pub(super) fn write(
        &self,
        dir: &Path,
        file: &str,
        mode: &str,
        campaign_id: &str,
        plan_id: &str,
    ) -> Result<PathBuf> {
        let document = TimingDocument {
            version: 1,
            mode,
            campaign_id,
            plan_id,
            phases: &self.phases,
            events: &self.events,
        };
        let bytes = serde_json::to_vec_pretty(&document)?;
        let path = dir.join(file);
        let mut output = File::create_new(&path)?;
        if let Err(error) = output.write_all(&bytes) {
            drop(output);
            let _ = fs::remove_file(&path);
            return Err(error.into());
        }
        Ok(path)
    }

    pub(super) fn emit(&self, path: &Path) {
        if Self::enabled() {
            eprint!("{}", self.render(path));
        }
    }

    pub(super) fn render(&self, path: &Path) -> String {
        let mut out = format!("分阶段计时：{}\n", path.display());
        for (label, disk, summary) in [
            ("预检", false, &self.phases.preflight),
            ("准备", false, &self.phases.prepare),
            ("盘摘要", true, &self.phases.disk_digest),
            ("启动前", false, &self.phases.pre_launch),
            ("执行", false, &self.phases.execute),
        ] {
            let _ = write!(
                out,
                "  {label}：{:.3}s（{} 次",
                summary.seconds, summary.count
            );
            if disk {
                let _ = write!(
                    out,
                    "，完整哈希 {} 次，缓存命中 {} 次，读取 {} 字节",
                    summary.full_hashes.unwrap_or(0),
                    summary.cache_hits.unwrap_or(0),
                    summary.hashed_bytes.unwrap_or(0)
                );
            }
            out.push_str("）\n");
        }
        out
    }
}

#[derive(Serialize)]
struct TimingDocument<'a> {
    version: u32,
    mode: &'a str,
    campaign_id: &'a str,
    plan_id: &'a str,
    phases: &'a TimingPhases,
    events: &'a [TimingEvent],
}
