use std::collections::BTreeMap;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::ltp;

/// Only a status in the requested libc at the exact disk-order position is a stop point.
/// Earlier tests may fail without invalidating the prefix.
pub(super) struct Tracker<'a> {
    arch: &'a str,
    libc: &'a str,
    cases: &'a [&'a str],
    target: &'a str,
    group: &'static str,
    active: bool,
    profile: bool,
    index: usize,
    running: bool,
    timeout: bool,
    summary: bool,
    counts: BTreeMap<String, usize>,
    line_number: usize,
}

impl<'a> Tracker<'a> {
    pub(super) fn new(arch: &'a str, libc: &'a str, cases: &'a [&'a str], target: &'a str) -> Self {
        Self {
            arch,
            libc,
            cases,
            target,
            group: "musl",
            active: false,
            profile: false,
            index: 0,
            running: false,
            timeout: false,
            summary: false,
            counts: BTreeMap::new(),
            line_number: 0,
        }
    }

    pub(super) fn line(&mut self, raw: &str) -> Result<Option<Value>> {
        self.line_number += 1;
        let clean = ltp::ANSI.replace_all(raw, "");
        for segment in clean.split('\r') {
            if let Some(event) = self
                .process(segment.trim())
                .with_context(|| format!("serial.log:{}", self.line_number))?
            {
                return Ok(Some(event));
            }
        }
        Ok(None)
    }

    fn process(&mut self, line: &str) -> Result<Option<Value>> {
        if let Some(c) = ltp::GROUP.captures(line) {
            if !self.active && !c[2].starts_with("ltp-") {
                return Ok(None);
            }
            ensure!(
                c[2].strip_prefix("ltp-") == Some(self.group),
                "unexpected group: {line}"
            );
            if &c[1] == "START" {
                ensure!(!self.active, "repeated group: {line}");
                self.active = true;
            } else {
                ensure!(
                    self.active && !self.running && self.index == self.cases.len(),
                    "incomplete group: {line}"
                );
                ensure!(
                    self.group == "musl" && self.libc == "glibc",
                    "group ended before target"
                );
                self.group = "glibc";
                self.active = false;
                self.profile = false;
                self.index = 0;
            }
        } else if line.starts_with("LTP profile:") {
            let count = self.cases.len();
            ensure!(self.active, "profile outside group");
            if self.index == 0 && !self.profile {
                ensure!(
                    line == format!("LTP profile: contest ({count} requested)"),
                    "wrong profile: {line}"
                );
                self.profile = true;
            } else {
                ensure!(
                    self.index == count
                        && line
                            == format!(
                                "LTP profile: contest ({count} executed, {count} requested)"
                            ),
                    "unexpected profile: {line}"
                );
            }
        } else if let Some(c) = ltp::RUN.captures(line) {
            ensure!(
                self.active
                    && self.profile
                    && !self.running
                    && self.cases.get(self.index).copied() == Some(&c[1]),
                "unexpected start at position {}: {line}",
                self.index + 1
            );
            self.running = true;
            self.timeout = false;
            self.summary = false;
        } else if line.starts_with("TIMEOUT LTP CASE") {
            let c = ltp::TIMEOUT.captures(line).context("malformed timeout")?;
            ensure!(
                self.running && !self.timeout && c[0] == *line && &c[1] == self.cases[self.index],
                "unexpected timeout: {line}"
            );
            self.timeout = true;
        } else if let Some(c) = ltp::STATUS.captures(line) {
            ensure!(
                self.running && &c[1] == "FAIL" && &c[2] == self.cases[self.index],
                "unexpected status: {line}"
            );
            let exit = c[3].parse::<u8>()?;
            self.running = false;
            self.index += 1;
            if self.group == self.libc && &c[2] == self.target {
                let passed = exit == 0
                    && !self.timeout
                    && self.counts.len() == 1
                    && self.counts.contains_key("TPASS");
                for key in ["TPASS", "TFAIL", "TBROK", "TCONF", "TWARN"] {
                    self.counts.entry(key.into()).or_default();
                }
                return Ok(Some(
                    json!({"arch":self.arch, "libc":self.libc, "name":self.target,
                    "ordinal":self.index, "line":self.line_number, "exit":exit,
                    "timeout":self.timeout, "assertions":self.counts, "passed":passed}),
                ));
            }
        } else if [
            "LTP runner:",
            "LTP runner stopped",
            "panicked at ",
            "RUN LTP CASE",
            "FAIL LTP CASE",
            "END LTP CASE",
            "#### OS COMP TEST GROUP START ltp-",
            "#### OS COMP TEST GROUP END ltp-",
        ]
        .iter()
        .any(|s| line.starts_with(s))
        {
            bail!("invalid prefix: {line}");
        } else if self.active
            && self.group == self.libc
            && self.cases.get(self.index) == Some(&self.target)
        {
            if line == "Summary:" {
                self.summary = true;
            } else if let Some(c) = ltp::ASSERTION.captures(line) {
                ensure!(
                    self.running && !self.summary,
                    "unattributed assertion: {line}"
                );
                if let Some(owner) = ltp::other_owner(&c[1], self.target) {
                    ensure!(
                        self.cases[..self.index].binary_search(&owner).is_err(),
                        "late assertion from {owner}"
                    );
                }
                *self.counts.entry(c[2].into()).or_default() += 1;
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const START: &str = "#### OS COMP TEST GROUP START ltp-musl ####";
    const PROFILE: &str = "LTP profile: contest (2 requested)";
    const FIRST: &[&str] = &[
        START,
        PROFILE,
        "RUN LTP CASE a",
        "a.c:1: TFAIL: failed",
        "TIMEOUT LTP CASE a: deadline observed",
        "FAIL LTP CASE a : 143",
    ];

    fn feed(tracker: &mut Tracker<'_>, lines: &[&str]) {
        for line in lines {
            assert!(tracker.line(line).unwrap().is_none(), "{line}");
        }
    }

    #[test]
    fn waits_for_matching_libc_and_ignores_earlier_failures() {
        let mut t = Tracker::new("la", "glibc", &["a", "a_64"], "a_64");
        feed(&mut t, FIRST);
        feed(
            &mut t,
            &[
                "RUN LTP CASE a_64",
                "FAIL LTP CASE a_64 : 0",
                "LTP profile: contest (2 executed, 2 requested)",
                "#### OS COMP TEST GROUP END ltp-musl ####",
                "\x1b[m#### OS COMP TEST GROUP START ltp-glibc ####\r",
            ],
        );
        feed(&mut t, &FIRST[1..]);
        feed(
            &mut t,
            &[
                "RUN LTP CASE a_64",
                "a.c:2: TPASS: mentions FAIL LTP CASE a_64 : 1",
                "Summary:",
            ],
        );
        let event = t.line("FAIL LTP CASE a_64 : 0").unwrap().unwrap();
        assert_eq!(event["libc"], "glibc");
        assert_eq!(event["assertions"]["TPASS"], 1);
        assert_eq!(event["passed"], true);
    }

    #[test]
    fn zero_exit_needs_clean_assertions_and_no_deadline() {
        for marker in ["TFAIL", "TBROK", "TCONF", "TWARN", "deadline", "none"] {
            let mut t = Tracker::new("rv", "musl", &["a", "b"], "b");
            feed(&mut t, FIRST);
            feed(&mut t, &["RUN LTP CASE b"]);
            if marker != "none" {
                feed(&mut t, &["b.c:1: TPASS: one"]);
                if marker == "deadline" {
                    feed(
                        &mut t,
                        &["TIMEOUT LTP CASE b: deadline observed; exit may have raced"],
                    );
                } else {
                    feed(&mut t, &[&format!("b.c:2: {marker}: two")]);
                }
            }
            assert_eq!(
                t.line("FAIL LTP CASE b : 0").unwrap().unwrap()["passed"],
                false
            );
        }
    }

    #[test]
    fn rejects_wrong_order_profile_and_conflicts() {
        for bad in [
            "RUN LTP CASE a",
            "FAIL LTP CASE a : 0",
            "FAIL LTP CASE b : 256",
            "END LTP CASE b : 0",
            "TIMEOUT LTP CASE a: deadline observed",
            "a.c:1: TPASS: late",
            "LTP runner: error",
            "#### OS COMP TEST GROUP START ltp-glibc ####",
        ] {
            let mut t = Tracker::new("la", "musl", &["a", "b"], "b");
            feed(&mut t, FIRST);
            feed(&mut t, &["RUN LTP CASE b"]);
            assert!(t.line(bad).is_err(), "{bad}");
        }
        let mut t = Tracker::new("la", "musl", &["a", "b"], "b");
        feed(&mut t, &[START]);
        assert!(t.line("LTP profile: contest (3 requested)").is_err());
        assert!(t.line("RUN LTP CASE a").is_err());
        feed(&mut t, &[PROFILE]);
        assert!(t.line("RUN LTP CASE b").is_err());
        feed(&mut t, &FIRST[2..]);
        feed(&mut t, &["RUN LTP CASE b", "Summary:"]);
        assert!(t.line("b.c:1: TPASS: after summary").is_err());
    }
}
