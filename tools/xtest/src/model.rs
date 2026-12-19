use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Attempt {
    pub arch: String,
    pub libc: String,
    pub name: String,
    pub ordinal: usize,
    pub log: String,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub exit: Option<i32>,
    pub timeout: bool,
    pub cleaned: Option<bool>,
    pub assertions: BTreeMap<String, Vec<usize>>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub id: String,
    pub fingerprint: String,
    pub directory: String,
    pub mode: String,
    pub revision: Option<String>,
    pub tree: Option<String>,
    pub source_verified: bool,
    pub manifest: serde_json::Value,
    pub summary: serde_json::Value,
    pub complete: Option<bool>,
    pub errors: Vec<String>,
    /// Parse diagnostics already represented by attempt outcomes (for example a
    /// timeout deadline marker). Entries here are not treated as infrastructure
    /// errors by `presentation::run_exit_status`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub test_diagnostics: Vec<String>,
    pub attempts: Vec<Attempt>,
    pub files: BTreeMap<String, String>,
}

impl Attempt {
    pub fn count(&self, kind: &str) -> usize {
        self.assertions.get(kind).map_or(0, Vec::len)
    }

    pub fn outcome(&self) -> &'static str {
        if !self.errors.is_empty() {
            return "conflict";
        }
        if self.start.is_none() {
            return "not_run";
        }
        let Some(exit) = self.exit else {
            return "incomplete";
        };
        if self.timeout {
            return "timeout";
        }
        if self.count("TFAIL") + self.count("TBROK") > 0 || self.cleaned == Some(false) {
            return "failed";
        }
        if self.count("TCONF") > 0 && matches!(exit, 0 | 32) {
            return if self.count("TPASS") > 0 {
                "partial_skip"
            } else {
                "skipped"
            };
        }
        if exit != 0 {
            return "failed";
        }
        if self.count("TWARN") > 0 {
            return "warning";
        }
        if self.count("TPASS") == 0 {
            return "no_assertions";
        }
        if self.cleaned != Some(true) {
            return "cleanup_unknown";
        }
        "passing"
    }
}
