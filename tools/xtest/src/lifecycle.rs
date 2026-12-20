mod execution;
mod probe_execution;
mod runtime;
mod source;
mod timing;

#[cfg(test)]
mod tests;

use std::{collections::BTreeMap, path::PathBuf};

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
pub(crate) use execution::execute_in;
pub(crate) use execution::execute_in_quiet;
pub use execution::{
    ExecuteOptions, ExecutionAttempt, ExecutionImport, ExecutionResult, ImportOptions, execute,
    resolve_results_dir,
};
pub use probe_execution::ProbeOptions;
pub(crate) use probe_execution::{ProbeRun, ProbeTargetResult, execute_probe};
#[cfg(test)]
pub(crate) use runtime::run_supervised_with;
pub(crate) use runtime::signals;
pub(crate) use runtime::{
    ChildReaders, Heartbeat, PROCESS_LOG, container_id, container_image, run_logged,
    spawn_logged_child, status_code,
};
pub(crate) use source::{file_hash, identity, prepare_scan, uuid_hex};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvocationSpec {
    pub arch: String,
    pub libc: Option<String>,
    pub cases: Vec<String>,
}

fn deserialize_profile<'de, D>(deserializer: D) -> std::result::Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let profile = Option::<String>::deserialize(deserializer)?;
    if let Some(value) = &profile
        && value != "contest"
    {
        return Err(<D::Error as serde::de::Error>::custom(format!(
            "invalid LTP profile: {value}"
        )));
    }
    Ok(profile)
}

struct PrepareOptions<'a> {
    parent_run_id: Option<&'a str>,
    quiet: bool,
    worktree_to_stdout: bool,
    probe: Option<&'a ProbeOptions>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunSpec {
    pub mode: String,
    pub invocations: Vec<InvocationSpec>,
    pub inputs: Vec<PathBuf>,
    pub patches: Vec<PathBuf>,
    pub timeout: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_profile")]
    pub profile: Option<String>,
    #[serde(default)]
    pub timing_exclusive: bool,
    #[serde(default)]
    pub verbose: bool,
}

impl RunSpec {
    fn validate(&self) -> Result<()> {
        ensure!(
            self.profile
                .as_deref()
                .is_none_or(|profile| profile == "contest"),
            "invalid LTP profile: {}",
            self.profile.as_deref().unwrap_or_default()
        );
        Ok(())
    }
}

struct Prepared {
    out: PathBuf,
    root: PathBuf,
    worktree: Option<PathBuf>,
    inputs: Option<Value>,
    image: String,
    toolchain: String,
    resources: BTreeMap<String, String>,
    disk: PathBuf,
    disk_baseline: source::DiskBaseline,
}
