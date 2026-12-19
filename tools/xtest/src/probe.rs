use std::{
    env, fs,
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Builtin {
    Pipe,
    Unix,
}

impl Builtin {
    pub fn identify(root: &Path, source: &Path) -> Result<Option<Self>> {
        let source = root.join(source).canonicalize()?;
        Ok(
            match source.strip_prefix(root).ok().and_then(Path::to_str) {
                Some("tests/probes/pipe-atomicity.c") => Some(Self::Pipe),
                Some("tests/probes/unix_abstract_bind_regression.c") => Some(Self::Unix),
                _ => None,
            },
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pipe => "pipe",
            Self::Unix => "unix",
        }
    }

    pub fn deadline(self) -> Result<Instant> {
        let key = match self {
            Self::Pipe => "PIPE_TEST_TIMEOUT",
            Self::Unix => "UNIX_ABSTRACT_BIND_TIMEOUT",
        };
        let seconds = env::var(key).unwrap_or_else(|_| "180".into());
        let seconds: u32 = seconds.parse().with_context(|| format!("invalid {key}"))?;
        ensure!(seconds > 0, "{key} must be positive");
        Ok(Instant::now() + Duration::from_secs(seconds.into()))
    }

    #[cfg(test)]
    pub fn verify(self, out: &Path, arch: &str, libc: &str) -> Result<()> {
        self.verify_evidence(out, arch, libc)?;
        self.assertion_check(out, arch)
    }

    pub(crate) fn verify_evidence(self, out: &Path, arch: &str, libc: &str) -> Result<()> {
        let manifest: Value = serde_json::from_slice(&fs::read(out.join("manifest.json"))?)?;
        let summary: Value = serde_json::from_slice(&fs::read(out.join("summary.json"))?)?;
        ensure!(
            manifest["arch"] == arch
                && manifest["replay"]["libc"] == libc
                && manifest["mode"] == "guest"
                && manifest["launch_check"] == "passed"
                && manifest["environment"]["SNAPSHOT"] == "y"
                && manifest["qemu_command"]
                    .as_array()
                    .is_some_and(|args| args.contains(&json!("-snapshot")))
                && manifest["artifact_conflicts"] == json!([])
                && manifest["source_conflict"] != true,
            "invalid probe launch evidence for {arch}/{libc}"
        );
        ensure!(
            summary["complete"] == true
                && summary["host_exit"] == 0
                && summary["errors"] == json!([])
                && summary["guest_status"] == json!([0]),
            "incomplete probe result for {arch}/{libc}"
        );
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn assertion_check(self, out: &Path, arch: &str) -> Result<()> {
        let bytes = fs::read(out.join(format!("{arch}.log")))?;
        let log = String::from_utf8_lossy(&bytes);
        self.check_assertions(&log)
    }

    pub(crate) fn check_assertions(self, log: &str) -> Result<()> {
        let ansi = Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]")?;
        self.assertions(&ansi.replace_all(log, ""))
    }

    fn assertions(self, log: &str) -> Result<()> {
        ensure!(!log.contains("FAIL:"), "probe reported FAIL");
        let has = |marker: &str| log.lines().any(|line| line.trim() == marker);
        match self {
            Self::Unix => ensure!(
                has("PASS all abstract socket lifetime regressions"),
                "missing Unix probe final PASS"
            ),
            Self::Pipe => {
                ensure!(
                    !log.contains("PIPE_ATOMICITY_FAIL"),
                    "pipe probe reported failure"
                );
                let passed = |case: &str| has(&format!("PIPE_ATOMICITY_PASS case={case}"));
                for case in [
                    "blocking_two_writer_atomicity",
                    "nonblocking_insufficient_space_eagain_no_partial",
                    "nonblocking_sufficient_space_full_write",
                    "resize_wakes_blocked_writer",
                    "closed_reader_epipe",
                ] {
                    ensure!(passed(case), "missing pipe assertion: {case}");
                }
                ensure!(
                    passed("large_nonblocking_short_write")
                        || passed("large_nonblocking_eagain_allowed"),
                    "missing large nonblocking write result"
                );
                ensure!(has("PIPE_ATOMICITY_ALL_PASS"), "missing pipe final PASS");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_requires_every_case_and_accepts_both_large_write_results() {
        let good = "PIPE_ATOMICITY_PASS case=blocking_two_writer_atomicity\n\
            PIPE_ATOMICITY_PASS case=nonblocking_insufficient_space_eagain_no_partial\n\
            PIPE_ATOMICITY_PASS case=nonblocking_sufficient_space_full_write\n\
            PIPE_ATOMICITY_PASS case=resize_wakes_blocked_writer\n\
            PIPE_ATOMICITY_PASS case=closed_reader_epipe\n\
            PIPE_ATOMICITY_PASS case=large_nonblocking_short_write\nPIPE_ATOMICITY_ALL_PASS\n";
        for line in good.lines() {
            assert!(Builtin::Pipe.assertions(&good.replace(line, "")).is_err());
        }
        Builtin::Pipe.assertions(good).unwrap();
        Builtin::Pipe
            .assertions(&good.replace("short_write", "eagain_allowed"))
            .unwrap();
        assert!(
            Builtin::Pipe
                .assertions(&format!("{good}PIPE_ATOMICITY_FAIL case=x"))
                .is_err()
        );
    }

    #[test]
    fn guest_success_requires_matching_libc_and_assertion_log() -> Result<()> {
        let out = tempfile::tempdir()?;
        let dir = out.path();
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec(&json!({
                "arch":"rv","replay":{"libc":"musl"},"mode":"guest","launch_check":"passed",
                "environment":{"SNAPSHOT":"y"},"qemu_command":["-snapshot"],"artifact_conflicts":[]
            }))?,
        )?;
        fs::write(
            dir.join("summary.json"),
            br#"{"complete":true,"host_exit":0,"guest_status":[0],"errors":[]}"#,
        )?;
        let verify = || Builtin::Unix.verify(dir, "rv", "musl");
        assert!(verify().is_err());
        let path = dir.join("rv.log");
        fs::write(&path, "REPLAY_STATUS=0\n")?;
        assert!(verify().is_err());
        let good = "\x1b[mPASS all abstract socket lifetime regressions\r\n";
        fs::write(&path, good)?;
        verify()?;
        assert!(Builtin::Unix.verify(dir, "rv", "glibc").is_err());
        fs::write(&path, format!("{good}FAIL: unexpected"))?;
        assert!(verify().is_err());
        Ok(())
    }
}
