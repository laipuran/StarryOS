use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::LazyLock,
};

use regex::Regex;

use crate::model::Attempt;

pub(crate) static ANSI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").unwrap());
pub(crate) static GROUP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#### OS COMP TEST GROUP (START|END) (\S+) ####$").unwrap());
static FILTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^#### Running filtered LTP case /(musl|glibc)/([^/\s]+) ####$").unwrap()
});
pub(crate) static RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^RUN LTP CASE ([^/\s]+)$").unwrap());
pub(crate) static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(FAIL|END) LTP CASE (\S+) : ([0-9]{1,3})$").unwrap());
pub(crate) static TIMEOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"TIMEOUT LTP CASE (\S+): deadline observed(; exit may have raced)?$").unwrap()
});
pub(crate) static ASSERTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([^\s:]+)(?::[0-9]+:\s+|\s+[0-9]+\s+)(TPASS|TFAIL|TBROK|TCONF|TWARN)\s*:")
        .unwrap()
});

pub(crate) fn other_owner<'a>(source: &'a str, name: &str) -> Option<&'a str> {
    let file = source.rsplit('/').next().unwrap();
    let owner = file.strip_suffix(".c").unwrap_or(file);
    (owner != name
        && name.strip_suffix("_64") != Some(owner)
        && name.strip_suffix("_16") != Some(owner))
    .then_some(owner)
}

fn conflict(
    attempt: &mut Attempt,
    errors: &mut Vec<String>,
    test_diagnostics: &mut Vec<String>,
    message: String,
) {
    attempt.cleaned = attempt.cleaned.filter(|ok| !ok);
    attempt.errors.push(message.clone());
    errors.push(message.clone());
    test_diagnostics.push(message);
}

fn advanced(attempt: &mut Attempt, mode: &str) {
    if matches!(mode, "runner" | "full")
        && attempt.exit.is_some()
        && attempt.errors.is_empty()
        && attempt.cleaned.is_none()
    {
        attempt.cleaned = Some(true);
    }
}

// 已审阅的 runner/src/main.rs 内容摘要，由 scripts/full_run.py 的 record_launch
// 写入 manifest.runner_source_sha256。当前摘要对应回收组长并扫描 /proc 确认
// 同一会话清组后才发布状态，仅在确认组长已退出时容忍到期 TERM 的 ESRCH 竞态，
// 且清组出错仍发布已取得状态一次并停止后项的 Runner；旧摘要保留用于已审阅历史
// 证据的重导与查询。修改 Runner 后必须先复核清组与失败停止行为，再更新此列表；
// 未知、缺失或畸形证据均不支持推断清组。
const REVIEWED_RUNNER_SOURCE_SHA256: &[&str] = &[
    "5859ba4124878bbb0360bcfb136cf930d790878a0080eee8c4f9c1e0198f91ff",
    // 旧版：先发布状态后清组，仅用于已审阅历史证据。
    "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3",
];

pub fn session_cleanup_supported(manifest: &serde_json::Value) -> bool {
    let hex64 = |value: Option<&serde_json::Value>| {
        value
            .and_then(serde_json::Value::as_str)
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    hex64(manifest.get("runner_sha256"))
        && manifest
            .get("runner_source_sha256")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|s| REVIEWED_RUNNER_SOURCE_SHA256.contains(&s))
}

pub fn parse(
    raw: &[u8],
    arch: &str,
    log: &str,
    expected: &BTreeMap<String, Vec<String>>,
    mode: &str,
) -> (Vec<Attempt>, Vec<String>) {
    let (attempts, errors, _) = parse_classified(raw, arch, log, expected, mode);
    (attempts, errors)
}

/// Parse with structured separation between diagnostics already represented by
/// attempt outcomes (conflicts and timeout deadlines) and structural/infra errors.
pub fn parse_classified(
    raw: &[u8],
    arch: &str,
    log: &str,
    expected: &BTreeMap<String, Vec<String>>,
    mode: &str,
) -> (Vec<Attempt>, Vec<String>, Vec<String>) {
    let mut attempts: Vec<Attempt> = Vec::new();
    let mut errors = Vec::new();
    let mut test_diagnostics = Vec::new();
    let mut slots = BTreeMap::<_, VecDeque<usize>>::new();
    for (libc, names) in expected {
        for (i, name) in names.iter().enumerate() {
            slots
                .entry((libc.clone(), name.clone()))
                .or_default()
                .push_back(i + 1);
        }
    }
    let text = String::from_utf8_lossy(raw);
    let mut counts = BTreeMap::<String, usize>::new();
    let mut seen = BTreeSet::new();
    let mut started = BTreeMap::<String, usize>::new();
    let mut group = None::<String>;
    let mut filtered = None::<String>;
    let mut current = None::<usize>;
    let mut full_tail = None::<usize>;
    let mut bad_group = false;
    let mut summary = false;
    for (i, raw_line) in text.lines().enumerate() {
        let line_no = i + 1;
        let clean = ANSI.replace_all(raw_line, "");
        let line = clean.trim();
        let issue = |reason: &str| format!("{log}:{line_no}: {reason}: {line}");
        if let Some(c) = GROUP.captures(line) {
            started.clear();
            let start = &c[1] == "START";
            let libc = c[2]
                .strip_prefix("ltp-")
                .filter(|s| matches!(*s, "musl" | "glibc"));
            if start && let Some(index) = full_tail.take() {
                advanced(&mut attempts[index], mode);
            }
            if let Some(active) = group.take() {
                let matched = !start && libc == Some(&active);
                if !matched {
                    errors.push(issue("missing or mismatched group end"));
                }
                if let Some(index) = current.take() {
                    let a = &mut attempts[index];
                    if !matched {
                        conflict(
                            a,
                            &mut errors,
                            &mut test_diagnostics,
                            issue("interrupted group"),
                        );
                    } else if mode == "runner" {
                        advanced(a, mode);
                    } else if mode == "full" {
                        full_tail = Some(index);
                    }
                }
            } else if !start && libc.is_some() {
                errors.push(issue("unmatched group end"));
            }
            filtered = None;
            if start && let Some(libc) = libc {
                bad_group = !seen.insert(libc.to_owned())
                    || (mode == "full" && libc == "musl" && seen.contains("glibc"));
                if bad_group {
                    errors.push(issue("repeated or out-of-order group"));
                }
                group = Some(libc.to_owned());
            }
            continue;
        }
        if mode == "shards"
            && let Some(c) = FILTER.captures(line)
        {
            started.clear();
            if group.is_some() {
                errors.push(issue("interrupted shard"));
            }
            group = Some(c[1].to_owned());
            filtered = Some(c[2].to_owned());
            current = None;
            bad_group = false;
            continue;
        }
        if line.starts_with("LTP runner stopped") || line.starts_with("panicked at ") {
            errors.push(issue("execution stopped"));
            full_tail = None;
            current = None;
            group = None;
            continue;
        }
        if line.starts_with("LTP runner:") {
            errors.push(issue("runner error"));
            if let Some(index) = current {
                attempts[index].cleaned = Some(false);
            }
            continue;
        }
        if let Some(c) = RUN.captures(line) {
            let Some(libc) = group.as_deref() else {
                errors.push(issue("start outside LTP group"));
                continue;
            };
            let name = &c[1];
            let count = counts.entry(libc.to_owned()).or_default();
            *count += 1;
            let slot = slots
                .get_mut(&(libc.to_owned(), name.to_owned()))
                .and_then(VecDeque::pop_front);
            let mut a = Attempt {
                arch: arch.into(),
                libc: libc.into(),
                name: name.into(),
                log: log.into(),
                ordinal: slot.unwrap_or_else(|| expected.get(libc).map_or(0, Vec::len) + *count),
                start: Some(line_no),
                ..Default::default()
            };
            if let Some(index) = current {
                let prev = &mut attempts[index];
                if prev.exit.is_none() {
                    conflict(
                        prev,
                        &mut errors,
                        &mut test_diagnostics,
                        issue("overlapping start"),
                    );
                    conflict(
                        &mut a,
                        &mut errors,
                        &mut test_diagnostics,
                        issue("ambiguous assertion owner"),
                    );
                } else {
                    advanced(prev, mode);
                }
            }
            if bad_group
                || (!expected.is_empty() && slot != Some(*count))
                || filtered.as_deref().is_some_and(|n| n != name)
            {
                conflict(
                    &mut a,
                    &mut errors,
                    &mut test_diagnostics,
                    issue("unexpected start or order"),
                );
            }
            current = Some(attempts.len());
            started.insert(name.to_owned(), attempts.len());
            attempts.push(a);
            summary = false;
            continue;
        }
        let marker = ["RUN", "FAIL", "END", "TIMEOUT"].iter().any(|action| {
            line.strip_prefix(action)
                .is_some_and(|rest| rest.starts_with(" LTP CASE "))
        });
        let timeout = TIMEOUT.captures(line);
        let assertion = ASSERTION.captures(line);
        let Some(index) = current else {
            if marker || timeout.is_some() || (assertion.is_some() && group.is_some()) {
                errors.push(issue("unmatched LTP output"));
            }
            continue;
        };
        let a = &mut attempts[index];
        if let Some(c) = STATUS.captures(line) {
            let action = if mode == "shards" { "END" } else { "FAIL" };
            if &c[1] == action
                && c[2] == a.name
                && a.exit.is_none()
                && let Ok(code) = c[3].parse::<u8>()
            {
                a.exit = Some(code.into());
                a.end = Some(line_no);
                if filtered.take().is_some() {
                    group = None;
                    current = None;
                }
            } else {
                if let Some(&owner) = started.get(&c[2])
                    && owner != index
                {
                    conflict(
                        &mut attempts[owner],
                        &mut errors,
                        &mut test_diagnostics,
                        issue("late status"),
                    );
                }
                conflict(
                    &mut attempts[index],
                    &mut errors,
                    &mut test_diagnostics,
                    issue("duplicate or invalid status"),
                );
            }
        } else if let Some(c) = timeout {
            if mode == "shards" || c[1] != a.name || a.exit.is_some() || a.timeout {
                conflict(
                    a,
                    &mut errors,
                    &mut test_diagnostics,
                    issue("unmatched or repeated timeout"),
                );
            } else {
                a.timeout = true;
                let message = issue("deadline");
                errors.push(message.clone());
                test_diagnostics.push(message);
            }
        } else if marker {
            conflict(
                a,
                &mut errors,
                &mut test_diagnostics,
                issue("malformed marker"),
            );
        } else if line == "Summary:" {
            summary = true;
        } else if let Some(c) = assertion {
            if a.exit.is_some() {
                conflict(
                    a,
                    &mut errors,
                    &mut test_diagnostics,
                    issue("assertion after status"),
                );
            } else if let Some(owner) = other_owner(&c[1], &a.name)
                && let Some(&previous) = started.get(owner)
                && previous != index
            {
                conflict(
                    a,
                    &mut errors,
                    &mut test_diagnostics,
                    issue("ambiguous assertion owner"),
                );
                conflict(
                    &mut attempts[previous],
                    &mut errors,
                    &mut test_diagnostics,
                    issue("possible late assertion"),
                );
            } else if summary {
                conflict(
                    a,
                    &mut errors,
                    &mut test_diagnostics,
                    issue("assertion after summary"),
                );
            } else if a.errors.is_empty() {
                a.assertions.entry(c[2].into()).or_default().push(line_no);
            } else {
                errors.push(issue("unattributed assertion"));
            }
        }
    }
    if let Some(libc) = group {
        errors.push(format!("{log}: missing end of ltp-{libc}"));
    }
    for a in &attempts {
        if a.exit.is_none() {
            errors.push(format!(
                "{log}:{}: missing status for {}",
                a.start.unwrap(),
                a.name
            ));
        }
    }
    for ((libc, name), positions) in slots {
        for ordinal in positions {
            attempts.push(Attempt {
                arch: arch.into(),
                libc: libc.clone(),
                name: name.clone(),
                log: log.into(),
                ordinal,
                ..Default::default()
            });
        }
    }
    attempts.sort_by_key(|a| (a.libc == "glibc", a.ordinal));
    (attempts, errors, test_diagnostics)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sha2::{Digest, Sha256};

    use super::*;

    fn runner(body: &str, names: &[&str]) -> (Vec<Attempt>, Vec<String>) {
        let log = format!(
            "#### OS COMP TEST GROUP START ltp-musl ####\r\n{body}#### OS COMP TEST GROUP END \
             ltp-musl ####\r\n"
        );
        let expected =
            BTreeMap::from([("musl".into(), names.iter().map(|s| s.to_string()).collect())]);
        parse(log.as_bytes(), "rv", "rv.log", &expected, "runner")
    }

    #[test]
    fn assertions_are_records_not_keywords() {
        let (a, errors) = runner(
            "RUN LTP CASE Wait_64.sh\r\nwaitpid01.c:85: \x1b[1;33mTCONF: \x1b[0mskipping\r\nWait \
             1  TPASS  : message mentions TFAIL: and TPASS\r\nplain text TBROK: \
             message\r\nwaitpid01.c:85: TCONF: skipping\r\nSummary:\r\nTPASS: 1\r\nFAIL LTP CASE \
             Wait_64.sh : 0\r\n",
            &["Wait_64.sh"],
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(a[0].assertions["TCONF"], [3, 6]);
        assert_eq!(a[0].assertions["TPASS"], [4]);
        assert_eq!(a[0].assertions.len(), 2);
        assert_eq!((a[0].start, a[0].end), (Some(2), Some(9)));
        assert_eq!(a[0].outcome(), "partial_skip");
    }

    #[test]
    fn repeats_deadline_and_unstarted_suffix() {
        let (a, _) = runner(
            "RUN LTP CASE x\nTIMEOUT LTP CASE x: deadline observed; exit may have raced\nFAIL LTP \
             CASE x : 0\nRUN LTP CASE x\nFAIL LTP CASE x : 0\nRUN LTP CASE y\nLTP runner: y: \
             leader not reaped\n",
            &["x", "x", "y", "x"],
        );
        assert_eq!(
            a.iter().map(Attempt::outcome).collect::<Vec<_>>(),
            ["timeout", "no_assertions", "incomplete", "not_run"]
        );
        assert_eq!(a[2].cleaned, Some(false));
        assert_eq!(a[3].ordinal, 4);
    }

    #[test]
    fn ambiguous_boundaries_block_passing() {
        for body in [
            "RUN LTP CASE y\nRUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE x : 0\n",
            "RUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE x : 0\nFAIL LTP CASE x : 0\n",
            "RUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE y : 0\n",
            "RUN LTP CASE y\nFAIL LTP CASE y : 0\nRUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE \
             x : 0\n",
        ] {
            let (a, errors) = runner(body, &["x", "y"]);
            assert!(!errors.is_empty());
            assert_eq!(a[0].outcome(), "conflict");
        }
    }

    #[test]
    fn late_output_is_not_evidence_for_next_case() {
        let (a, _) = runner(
            "RUN LTP CASE x\nx.c:9: TPASS: ok\nFAIL LTP CASE x : 0\nRUN LTP CASE y\nx.c:10: \
             TPASS: late\nFAIL LTP CASE y : 0\n",
            &["x", "y"],
        );
        assert_eq!(a[1].count("TPASS"), 0);
        assert!(a.iter().all(|a| a.outcome() == "conflict"));
    }

    #[test]
    fn getegid_16_uses_the_current_case_for_shared_source_assertions() {
        let (a, errors) = runner(
            "RUN LTP CASE getegid01\ngetegid01.c:41: TPASS: ok\nFAIL LTP CASE getegid01 : 0\n\
             RUN LTP CASE getegid01_16\ngetegid01.c:41: TPASS: ok\nFAIL LTP CASE getegid01_16 : 0\n",
            &["getegid01", "getegid01_16"],
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(a.len(), 2);
        assert!(
            a.iter()
                .all(|a| a.count("TPASS") == 1 && a.outcome() == "passing")
        );
    }

    #[test]
    fn shared_source_assertions_belong_to_current_64_variant() {
        let (a, errors) = runner(
            "RUN LTP CASE fcntl02\nfcntl02.c:41: TPASS: ok\nFAIL LTP CASE fcntl02 : 0\n\
             RUN LTP CASE fcntl02_64\nfcntl02.c:41: TPASS: ok\nFAIL LTP CASE fcntl02_64 : 0\n",
            &["fcntl02", "fcntl02_64"],
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(a.len(), 2);
        assert_eq!(
            (a[0].name.as_str(), a[0].ordinal, a[0].count("TPASS")),
            ("fcntl02", 1, 1)
        );
        assert_eq!(
            (a[1].name.as_str(), a[1].ordinal, a[1].count("TPASS")),
            ("fcntl02_64", 2, 1)
        );
        assert!(a.iter().all(|a| a.outcome() == "passing"));
    }

    #[test]
    fn repeated_requests_keep_positions_and_64_assertions() {
        let (a, errors) = runner(
            "RUN LTP CASE fcntl02\nfcntl02.c:1: TPASS: a\nFAIL LTP CASE fcntl02 : 0\n\
             RUN LTP CASE fcntl02_64\nfcntl02.c:1: TPASS: a\nfcntl02.c:2: TPASS: b\nFAIL LTP \
             CASE fcntl02_64 : 0\n\
             RUN LTP CASE fcntl02\nfcntl02.c:1: TPASS: a\nfcntl02.c:2: TPASS: b\nfcntl02.c:3: \
             TPASS: c\nFAIL LTP CASE fcntl02 : 0\n\
             RUN LTP CASE fcntl02_64\nfcntl02.c:1: TPASS: a\nfcntl02.c:2: TPASS: b\nfcntl02.c:3: \
             TPASS: c\nfcntl02.c:4: TPASS: d\nFAIL LTP CASE fcntl02_64 : 0\n",
            &["fcntl02", "fcntl02_64", "fcntl02", "fcntl02_64"],
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(
            a.iter()
                .map(|a| (a.name.as_str(), a.ordinal, a.count("TPASS"), a.outcome()))
                .collect::<Vec<_>>(),
            [
                ("fcntl02", 1, 1, "passing"),
                ("fcntl02_64", 2, 2, "passing"),
                ("fcntl02", 3, 3, "passing"),
                ("fcntl02_64", 4, 4, "passing"),
            ]
        );
    }

    #[test]
    fn unrelated_late_assertion_still_conflicts_with_64_variant() {
        let (a, errors) = runner(
            "RUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE x : 0\n\
             RUN LTP CASE fcntl02_64\nx.c:2: TPASS: late\nFAIL LTP CASE fcntl02_64 : 0\n",
            &["x", "fcntl02_64"],
        );
        assert!(
            errors
                .iter()
                .any(|e| e.contains("ambiguous assertion owner"))
        );
        assert!(errors.iter().any(|e| e.contains("possible late assertion")));
        assert_eq!(a[1].count("TPASS"), 0);
        assert_eq!(a[0].outcome(), "conflict");
        assert_eq!(a[1].outcome(), "conflict");
    }

    #[test]
    fn missing_status_keeps_64_assertions_without_owner_conflict() {
        let (a, errors) = runner(
            "RUN LTP CASE fcntl02_64\nfcntl02.c:41: TPASS: ok\n",
            &["fcntl02_64"],
        );
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].count("TPASS"), 1);
        assert_eq!(a[0].outcome(), "incomplete");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("missing status for fcntl02_64"))
        );
        assert!(
            !errors
                .iter()
                .any(|e| e.contains("ambiguous assertion owner"))
        );
    }

    #[test]
    fn out_of_order_64_case_still_conflicts() {
        let (a, errors) = runner(
            "RUN LTP CASE y\ny.c:1: TPASS: ok\nFAIL LTP CASE y : 0\n\
             RUN LTP CASE fcntl02_64\nfcntl02.c:1: TPASS: ok\nFAIL LTP CASE fcntl02_64 : 0\n",
            &["fcntl02_64", "y"],
        );
        assert_eq!(
            a.iter().map(Attempt::outcome).collect::<Vec<_>>(),
            ["conflict", "conflict"]
        );
        assert!(
            errors
                .iter()
                .filter(|e| e.contains("unexpected start or order"))
                .count()
                == 2
        );
        assert!(
            !errors
                .iter()
                .any(|e| e.contains("ambiguous assertion owner"))
        );
    }

    #[test]
    fn session_cleanup_requires_valid_artifact_and_reviewed_source() {
        let runner = "a".repeat(64);
        let current = format!(
            "{:x}",
            Sha256::digest(include_bytes!("../../../runner/src/main.rs"))
        );
        let historical = "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3";
        for source in [current.as_str(), historical] {
            assert!(session_cleanup_supported(&json!({
                "runner_sha256": runner,
                "runner_source_sha256": source,
            })));
            for manifest in [
                json!({"runner_source_sha256": source}),
                json!({"runner_sha256": null, "runner_source_sha256": source}),
                json!({"runner_sha256": runner, "runner_source_sha256": null}),
                json!({"runner_sha256": runner}),
                json!({"runner_sha256": runner, "runner_source_sha256": "0".repeat(64)}),
                json!({"runner_sha256": "a".repeat(63), "runner_source_sha256": source}),
                json!({"runner_sha256": "g".repeat(64), "runner_source_sha256": source}),
            ] {
                assert!(!session_cleanup_supported(&manifest), "{manifest}");
            }
        }
    }

    #[test]
    fn assertions_after_status_remain_conflicts() {
        let (a, errors) = runner(
            "RUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE x : 137\nx.c:2: TFAIL: late\n",
            &["x"],
        );
        assert_eq!(a[0].exit, Some(137));
        assert_eq!(a[0].count("TPASS"), 1);
        assert_eq!(a[0].count("TFAIL"), 0);
        assert_eq!(a[0].outcome(), "conflict");
        assert!(
            errors.iter().any(|e| e.contains("assertion after status")),
            "{errors:?}"
        );
    }

    #[test]
    fn full_end_alone_does_not_prove_cleanup() {
        let log = b"#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE x\nx.c:1: TPASS: ok\nFAIL LTP CASE x : 0\n#### OS COMP TEST GROUP END ltp-musl ####\n";
        let (a, _) = parse(log, "rv", "rv.log", &BTreeMap::new(), "full");
        assert_eq!(a[0].outcome(), "cleanup_unknown");
    }

    #[test]
    fn shard_forms_have_no_runner_cleanup() {
        for log in [
            "#### Running filtered LTP case /glibc/y ####\nRUN LTP CASE y\ny.c:3: TPASS: ok\nEND \
             LTP CASE y : 0\n",
            "#### OS COMP TEST GROUP START ltp-glibc ####\nRUN LTP CASE y\ny.c:3: TPASS: ok\nEND \
             LTP CASE y : 0\n#### OS COMP TEST GROUP END ltp-glibc ####\n",
        ] {
            let (a, errors) = parse(log.as_bytes(), "la", "la.log", &BTreeMap::new(), "shards");
            assert!(errors.is_empty(), "{errors:?}");
            assert_eq!(a[0].libc, "glibc");
            assert_eq!(a[0].outcome(), "cleanup_unknown");
        }
    }

    #[test]
    fn interrupted_full_keeps_both_libcs_and_unfinished_attempt() {
        let expected = BTreeMap::from([
            (
                "musl".into(),
                vec!["a".into(), "shm_test".into(), "z".into()],
            ),
            ("glibc".into(), vec!["a".into()]),
        ]);
        let log = b"#### OS COMP TEST GROUP START ltp-musl ####\n\
                    RUN LTP CASE a\na.c:9: TPASS: ok\nFAIL LTP CASE a : 0\n\
                    RUN LTP CASE shm_test\nContinue? (y/n) TIMEOUT LTP CASE shm_test: deadline observed\n\
                    panicked at src/main.rs:9\n";
        let (a, errors) = parse(log, "rv", "rv.log", &expected, "full");
        assert_eq!(
            a.iter().map(Attempt::outcome).collect::<Vec<_>>(),
            ["passing", "incomplete", "not_run", "not_run"]
        );
        assert!(a[1].timeout);
        assert_eq!(a[3].libc, "glibc");
        assert!(errors.iter().any(|e| e.contains("rv.log:7:")));
    }
}
