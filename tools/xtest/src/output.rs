//! Shared JSON document output for `xtest` commands.
//!
//! Query and execution commands share one envelope:
//! `{"schema_version": 1, "rules": RULES, "data": ...}`. Commands own the
//! schema of `data`; execution failures still emit a valid document so callers
//! can inspect exit status and diagnostics without parsing stderr.

use std::{
    fs::File,
    io::{self, Write},
    os::fd::AsFd,
    path::Path,
    process::Stdio,
};

use anyhow::Result;
use serde::{Serialize, Serializer, ser::SerializeStruct};
use serde_json::{Value, json};

use crate::store::RULES;

pub const SCHEMA_VERSION: i64 = 1;

/// Stable execution outcome vocabulary shared by all execution commands.
///
/// Serialized as lower-case snake_case strings in JSON `exit_class` fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitClass {
    Success,
    TestFailure,
    ShardFailure,
    InfrastructureFailure,
    Cancelled,
}

impl ExitClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::TestFailure => "test_failure",
            Self::ShardFailure => "shard_failure",
            Self::InfrastructureFailure => "infrastructure_failure",
            Self::Cancelled => "cancelled",
        }
    }

    /// Aggregation precedence when one execution records multiple causes:
    /// cancellation and infrastructure failures dominate shard execution
    /// failures, which dominate test failures, which dominate success.
    pub const fn rank(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::TestFailure => 1,
            Self::ShardFailure => 2,
            Self::InfrastructureFailure => 3,
            Self::Cancelled => 4,
        }
    }

    pub const fn combine(self, other: Self) -> Self {
        if self.rank() >= other.rank() {
            self
        } else {
            other
        }
    }

    /// Process exit-code contract for `run`/`full`.
    pub const fn run_exit_code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::TestFailure => 2,
            Self::ShardFailure | Self::InfrastructureFailure | Self::Cancelled => 1,
        }
    }
}

/// Typed execution result pairing the classification with the actual process
/// exit code. Commands construct this directly from internal execution state;
/// JSON serialization never infers a class from numeric exit codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExitStatus {
    pub class: ExitClass,
    pub code: u8,
}

impl ExitStatus {
    pub const SUCCESS: Self = Self {
        class: ExitClass::Success,
        code: 0,
    };

    pub const fn new(class: ExitClass, code: u8) -> Self {
        Self { class, code }
    }

    pub const fn infrastructure(code: u8) -> Self {
        Self::new(ExitClass::InfrastructureFailure, code)
    }

    pub const fn test_failure(code: u8) -> Self {
        Self::new(ExitClass::TestFailure, code)
    }

    pub const fn cancelled(code: u8) -> Self {
        Self::new(ExitClass::Cancelled, code)
    }

    pub const fn combine_class(self, class: ExitClass) -> Self {
        Self {
            class: self.class.combine(class),
            code: self.code,
        }
    }
}

impl Serialize for ExitStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("ExitStatus", 2)?;
        state.serialize_field("exit_code", &self.code)?;
        state.serialize_field("exit_class", &self.class)?;
        state.end()
    }
}

pub fn document(data: Value) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "rules": RULES,
        "data": data,
    })
}

pub fn emit(data: &Value) -> Result<()> {
    // Serialize before touching stdout; every write error then remains a
    // std::io::Error so callers can recognize a closed pipe consistently.
    let text = serde_json::to_string(&document(data.clone()))?;
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

pub fn is_broken_pipe(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .downcast_ref::<io::Error>()
            .is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
    })
}

/// Build a run/full-shaped failure document before execution evidence exists.
pub fn infrastructure_failure(errors: &[String], mode: Option<&str>) -> Value {
    json!({
        "campaign": null,
        "campaign_id": null,
        "plan_id": null,
        "mode": mode,
        "exit_code": 1,
        "exit_class": ExitClass::InfrastructureFailure,
        "errors": errors,
        "attempts": [],
    })
}

/// Build a scan/resume-shaped failure document before evidence exists.
pub fn scan_failure(mode: &str, evidence: Option<&Path>, errors: &[String]) -> Value {
    json!({
        "mode": mode,
        "evidence": evidence.map(|path| path.display().to_string()),
        "run_id": null,
        "plan_id": null,
        "resumed_from": null,
        "source_results_csv": null,
        "exit_code": 1,
        "exit_class": ExitClass::InfrastructureFailure,
        "no_unfinished_shards": false,
        "errors": errors,
        "requests": [],
        "shards": [],
        "summary": null,
        "summary_path": null,
        "results_csv": null,
        "manifest_path": null,
        "process_log": null,
    })
}

/// Build a probe-shaped failure document before any target evidence exists.
pub fn probe_failure(errors: &[String]) -> Value {
    json!({
        "mode": "probe",
        "source": null,
        "guest": null,
        "cflags": null,
        "builtin": null,
        "exit_code": 1,
        "exit_class": ExitClass::InfrastructureFailure,
        "errors": errors,
        "targets": [],
    })
}

/// Build a command-specific failure document for early schedule errors.
pub fn schedule_failure(mode: Option<&str>, errors: &[String]) -> Value {
    match mode {
        Some(mode @ ("scan" | "resume")) => scan_failure(mode, None, errors),
        Some("probe") => probe_failure(errors),
        _ => infrastructure_failure(errors, mode),
    }
}

/// Duplicate the current stderr stream for child processes whose output must
/// stay off stdout in JSON mode.
pub fn stderr_stdio() -> Result<Stdio> {
    let fd = io::stderr().as_fd().try_clone_to_owned()?;
    Ok(Stdio::from(File::from(fd)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_class_serializes_stable_lowercase_names() {
        for (class, expected) in [
            (ExitClass::Success, "success"),
            (ExitClass::TestFailure, "test_failure"),
            (ExitClass::ShardFailure, "shard_failure"),
            (ExitClass::InfrastructureFailure, "infrastructure_failure"),
            (ExitClass::Cancelled, "cancelled"),
        ] {
            assert_eq!(class.as_str(), expected);
            assert_eq!(serde_json::to_value(class).unwrap(), json!(expected));
        }
    }

    #[test]
    fn exit_class_priority_keeps_cancellation_and_infrastructure_over_shard_failure() {
        use ExitClass::*;
        assert_eq!(Success.combine(Success), Success);
        assert_eq!(TestFailure.combine(Success), TestFailure);
        assert_eq!(ShardFailure.combine(TestFailure), ShardFailure);
        assert_eq!(
            InfrastructureFailure.combine(ShardFailure),
            InfrastructureFailure
        );
        assert_eq!(
            ShardFailure.combine(InfrastructureFailure),
            InfrastructureFailure
        );
        assert_eq!(Cancelled.combine(InfrastructureFailure), Cancelled);
        assert_eq!(InfrastructureFailure.combine(Cancelled), Cancelled);
        assert_eq!(Cancelled.combine(ShardFailure), Cancelled);
        assert_eq!(Success.run_exit_code(), 0);
        assert_eq!(TestFailure.run_exit_code(), 2);
        assert_eq!(ShardFailure.run_exit_code(), 1);
        assert_eq!(InfrastructureFailure.run_exit_code(), 1);
        assert_eq!(Cancelled.run_exit_code(), 1);
    }

    #[test]
    fn early_failure_documents_use_infrastructure_exit_class() {
        let errors = vec!["boom".to_owned()];
        for document in [
            infrastructure_failure(&errors, Some("runner")),
            scan_failure("resume", None, &errors),
            probe_failure(&errors),
            schedule_failure(Some("full"), &errors),
        ] {
            assert_eq!(document["exit_code"], json!(1));
            assert_eq!(document["exit_class"], json!("infrastructure_failure"));
        }
    }
}
