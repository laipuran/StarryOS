use std::{collections::BTreeMap, fs, io::ErrorKind, path::Path, process::Command};

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{
    ltp,
    model::{Attempt, Run},
};

type Expected = BTreeMap<String, Vec<String>>;

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn trusted_sha256(value: &Value) -> Option<String> {
    let raw = value.as_str()?;
    let hex = raw.strip_prefix("sha256:").unwrap_or(raw);
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

// The collector records the replay disk digest at launch. Current bytes and
// the manifest digest must agree before the run can support admission.
fn check_replay_disk(run: &mut Run, inputs: &Value) {
    // Full runs also attach a Runner disk, but only replay archives it locally.
    let replay_expected = !run.manifest["replay"].is_null()
        || !inputs["replay"].is_null()
        || matches!(run.manifest["mode"].as_str(), Some("runner" | "guest"))
        || run.files.contains_key("replay.img")
        || run.manifest["extra_disk"]
            .as_str()
            .is_some_and(|path| Path::new(path).ends_with("replay.img"));
    if !replay_expected {
        return;
    }
    let Some(expected) = run
        .manifest
        .get("extra_disk_sha256")
        .and_then(trusted_sha256)
    else {
        run.errors
            .push("replay disk unverified: missing trusted extra_disk_sha256".into());
        return;
    };
    match run.files.get("replay.img") {
        None => run.errors.push("missing replay.img".into()),
        Some(actual) if *actual != expected => run
            .errors
            .push("replay disk conflict: replay.img differs from extra_disk_sha256".into()),
        Some(_) => {}
    }
}

// 采集器把原件平铺在单轮目录中。解析和指纹使用同一份字节。
fn read(run: &mut Run, name: &str) -> Result<Option<Vec<u8>>> {
    ensure!(
        Path::new(name).file_name() == Some(name.as_ref()),
        "unsafe evidence path: {name}"
    );
    let path = Path::new(&run.directory).join(name);
    match path.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        metadata => ensure!(metadata?.is_file(), "not a regular evidence file: {name}"),
    }
    let bytes = fs::read(&path).with_context(|| path.display().to_string())?;
    run.files.insert(name.into(), sha256(&bytes));
    Ok(Some(bytes))
}

fn json(run: &mut Run, name: &str) -> Result<Value> {
    let Some(bytes) = read(run, name)? else {
        return Ok(Value::Null);
    };
    let value: Value = serde_json::from_slice(&bytes).context(name.to_owned())?;
    ensure!(value.is_object(), "expected object in {name}");
    Ok(value)
}

fn clean_tree(run: &Run, inputs: &Value) -> Option<String> {
    let revision = run.revision.as_deref()?;
    if revision.len() != 40
        || !revision.bytes().all(|b| b.is_ascii_hexdigit())
        || run.files.get("combined.patch")? != &sha256(b"")
        || run
            .files
            .keys()
            .any(|n| n.ends_with(".patch") && n != "combined.patch")
    {
        return None;
    }
    for record in [&run.manifest, inputs].into_iter().filter(|v| !v.is_null()) {
        for field in ["untracked", "included", "patches"] {
            if !record[field].as_array()?.is_empty() {
                return None;
            }
        }
    }
    let output = Command::new("git")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args([
            "--no-replace-objects",
            "rev-parse",
            "--verify",
            &format!("{revision}^{{tree}}"),
        ])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().into())
}

pub fn load(dir: &Path) -> Result<Run> {
    let dir = dir.canonicalize()?;
    let mut run = Run {
        directory: dir.to_str().context("non-UTF-8 evidence directory")?.into(),
        ..Run::default()
    };
    run.manifest = json(&mut run, "manifest.json")?;
    run.summary = json(&mut run, "summary.json")?;
    let inputs = json(&mut run, "inputs.json")?;
    for entry in fs::read_dir(&dir)? {
        let name = entry?.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.ends_with(".patch")
            || name.ends_with("-timeline.log")
            || matches!(
                name,
                "guest.sh"
                    | "source.ls-tree"
                    | "probe.c"
                    | "compile.json"
                    | "compile.log"
                    | "probe"
                    | "replay.img"
                    | "resources.csv"
                    | "summary.txt"
                    | "build-rv.log"
                    | "build-la.log"
            )
        {
            read(&mut run, name)?;
        }
    }
    check_replay_disk(&mut run, &inputs);
    run.revision = run.manifest["revision"].as_str().map(str::to_owned);
    run.tree = run.manifest["source_tree"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    run.source_verified = run.tree.is_some() && run.manifest["source_verified"] == true;
    if run.manifest["source_conflict"] == true
        || run.manifest["patch_sha256"]
            .as_str()
            .is_some_and(|hash| run.files.get("combined.patch").map(String::as_str) != Some(hash))
    {
        run.source_verified = false;
        run.errors.push("source conflict".into());
    }
    if run.manifest["artifact_conflicts"]
        .as_array()
        .is_some_and(|a| !a.is_empty())
    {
        run.errors.push("artifact conflict".into());
    }
    if run.manifest.get("source_tree").is_none() && run.manifest.get("source_verified").is_none() {
        run.tree = clean_tree(&run, &inputs);
    }
    if let Some(csv) = read(&mut run, "results.csv")? {
        run.mode = "shards".into();
        shards(&mut run, std::str::from_utf8(&csv).context("results.csv")?)?;
    } else if run.files.contains_key("build-rv.log") || run.files.contains_key("build-la.log") {
        run.mode = "shards".into();
        run.errors
            .push("missing results.csv; check shard build logs".into());
    } else {
        single(&mut run, &inputs)?;
    }
    run.fingerprint = sha256(&serde_json::to_vec(&run.files)?);
    run.id = run.manifest["run_id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(&run.fingerprint)
        .into();
    Ok(run)
}

fn parse_log(run: &mut Run, arch: &str, log: &str, expected: &Expected, raw: &[u8]) {
    let (mut attempts, errors, test_diagnostics) =
        ltp::parse_classified(raw, arch, log, expected, &run.mode);
    if !ltp::session_cleanup_supported(&run.manifest) {
        for attempt in &mut attempts {
            attempt.cleaned = attempt.cleaned.filter(|ok| !ok);
        }
    }
    run.attempts.extend(attempts);
    run.errors.extend(errors);
    run.test_diagnostics.extend(test_diagnostics);
}

fn single(run: &mut Run, inputs: &Value) -> Result<()> {
    let m = &run.manifest;
    let arch = match m["arch"].as_str() {
        Some("rv") => "rv",
        Some("la") => "la",
        Some(other) => anyhow::bail!("invalid architecture: {other}"),
        None => {
            run.errors.push("missing manifest architecture".into());
            match (
                Path::new(&run.directory).join("rv.log").try_exists()?,
                Path::new(&run.directory).join("la.log").try_exists()?,
            ) {
                (true, false) => "rv",
                (false, true) => "la",
                _ => anyhow::bail!("cannot identify test-full architecture"),
            }
        }
    };
    if let (Some(a), Some(b)) = (m.get("replay"), inputs.get("replay"))
        && a != b
    {
        run.errors
            .push("replay conflict: manifest.json vs inputs.json".into());
    }
    let replay = m
        .get("replay")
        .filter(|v| !v.is_null())
        .unwrap_or(&inputs["replay"]);
    let mut requested = Expected::new();
    let replay_mode = if replay.is_null() {
        None
    } else {
        let cases: Vec<String> =
            serde_json::from_value(replay["cases"].clone()).context("replay.cases")?;
        if cases.is_empty() {
            Some("guest")
        } else {
            requested.insert(
                replay["libc"].as_str().context("replay.libc")?.into(),
                cases,
            );
            Some("runner")
        }
    };
    let mut modes = [
        m["mode"].as_str(),
        run.summary["mode"].as_str(),
        replay_mode,
    ]
    .into_iter()
    .flatten();
    let mode = modes.next().unwrap_or("full");
    ensure!(
        matches!(mode, "full" | "runner" | "guest"),
        "invalid mode: {mode}"
    );
    run.mode = mode.into();
    if inputs["replay"]["cases"]
        .as_array()
        .is_some_and(Vec::is_empty)
    {
        run.mode = "guest".into();
    }
    for other in modes {
        if other != mode {
            run.errors.push(format!("mode conflict: {mode} vs {other}"));
            if other == "guest" {
                run.mode = other.into();
            }
        }
    }
    let expected = if let Some(value) = m.get("expected").filter(|v| !v.is_null()) {
        let names: Expected = serde_json::from_value(value.clone()).context("manifest.expected")?;
        if !requested.is_empty() && names != requested {
            run.errors
                .push("expected list conflicts with replay".into());
        }
        names
    } else {
        requested
    };
    for (libc, names) in &expected {
        ensure!(
            matches!(libc.as_str(), "musl" | "glibc") && names.iter().all(|s| !s.is_empty()),
            "invalid expected list: {libc}"
        );
    }
    if run.summary.is_null() {
        run.errors.push("missing summary.json".into());
    }
    run.complete = run.summary["complete"].as_bool();
    if let Some(errors) = run.summary["errors"].as_array() {
        run.errors
            .extend(errors.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    if let Some(code) = run.summary["host_exit"].as_i64().filter(|&n| n != 0) {
        run.errors.push(format!("host_exit={code}"));
    }
    if let Some(snapshot) = m["environment"]["SNAPSHOT"].as_str().filter(|s| *s != "y") {
        run.errors.push(format!("SNAPSHOT={snapshot}"));
    }
    let log = format!("{arch}.log");
    let Some(raw) = read(run, &log)? else {
        run.errors.push(format!("missing {log}"));
        return Ok(());
    };
    if run.mode != "guest" {
        parse_log(run, arch, &log, &expected, &raw);
        check_summary(run, &expected);
    }
    Ok(())
}

fn check_summary(run: &mut Run, expected: &Expected) {
    for libc in ["musl", "glibc"] {
        let stats = &run.summary["ltp"][libc];
        let attempts = run.attempts.iter().filter(|a| a.libc == libc);
        let started = attempts.clone().filter(|a| a.start.is_some()).count();
        let statuses = attempts.clone().filter(|a| a.exit.is_some()).count();
        let nonzero = attempts
            .clone()
            .filter(|a| a.exit.is_some_and(|v| v != 0))
            .count();
        let timeouts = attempts.filter(|a| a.timeout).count();
        for (key, count) in [
            ("expected", expected.get(libc).map(Vec::len)),
            ("started", Some(started)),
            ("statuses", Some(statuses)),
            ("nonzero", Some(nonzero)),
            ("timeouts", Some(timeouts)),
        ] {
            if let (Some(reported), Some(actual)) = (stats[key].as_u64(), count)
                && reported != actual as u64
            {
                run.errors.push(format!(
                    "summary conflict: {libc}.{key}={reported}, observed {actual}"
                ));
            }
        }
        let total = expected
            .get(libc)
            .map(|names| names.len() as u64)
            .or_else(|| stats["expected"].as_u64());
        if run.complete == Some(true)
            && (started != statuses || total.is_some_and(|n| n != started as u64))
        {
            run.errors.push(format!(
                "summary conflict: complete but incomplete {libc} coverage"
            ));
        }
    }
}

// Python csv.writer 会为批次中的逗号加引号，并将字段内的引号写成两个。
pub(crate) fn csv_rows(text: &str) -> Result<Vec<Vec<String>>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut closed = false;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' && chars.next_if_eq(&'"').is_none() {
                quoted = false;
                closed = true;
            } else {
                field.push(c);
            }
        } else if matches!(c, ',' | '\r' | '\n') {
            row.push(std::mem::take(&mut field));
            closed = false;
            if c != ',' {
                if c == '\r' {
                    chars.next_if_eq(&'\n');
                }
                rows.push(std::mem::take(&mut row));
            }
        } else {
            ensure!(!closed, "unexpected text after CSV quote");
            if c == '"' {
                ensure!(field.is_empty(), "unexpected CSV quote");
                quoted = true;
            } else {
                field.push(c);
            }
        }
    }
    ensure!(!quoted, "unterminated CSV quote");
    if closed || !row.is_empty() || !field.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn outcomes_conflict(recorded: &[Value], parsed: &[Attempt]) -> bool {
    recorded.len() != parsed.len()
        || parsed.iter().any(|a| {
            let actual = match (a.start, a.exit) {
                (None, _) => "not_started".into(),
                (_, None) => "unfinished".into(),
                (_, Some(code)) => Value::from(code),
            };
            recorded.get(a.ordinal.wrapping_sub(1)) != Some(&actual)
        })
}

// Without the original log only the CSV outcomes and recovery origin remain
// reviewable; assertions and cleanup stay explicitly unverifiable.
fn missing_log_attempts(
    run: &mut Run,
    arch: &str,
    log: &str,
    expected: &Expected,
    recorded: &[Value],
    line: usize,
) {
    let mut conflict = recorded.len() != expected.values().map(Vec::len).sum::<usize>();
    for (libc, names) in expected {
        for (index, name) in names.iter().enumerate() {
            let mut attempt = Attempt {
                arch: arch.into(),
                libc: libc.clone(),
                name: name.clone(),
                ordinal: index + 1,
                log: log.into(),
                ..Default::default()
            };
            let outcome = recorded.get(index);
            match outcome {
                Some(Value::String(value))
                    if matches!(value.as_str(), "not_started" | "unfinished") => {}
                Some(Value::Number(value)) => {
                    attempt.exit = value.as_i64().and_then(|code| code.try_into().ok());
                    conflict |= attempt.exit.is_none();
                }
                Some(_) | None => conflict = true,
            }
            attempt.errors.push(format!(
                "results.csv record {line}: outcome {}; missing original log; assertions and cleanup unverifiable",
                outcome.unwrap_or(&Value::Null)
            ));
            run.attempts.push(attempt);
        }
    }
    if conflict {
        run.errors
            .push(format!("results.csv record {line}: outcome conflict"));
    }
}

fn shards(run: &mut Run, text: &str) -> Result<()> {
    let mut rows = csv_rows(text)?.into_iter();
    let header = rows.next().context("empty results.csv")?;
    ensure!(
        matches!(header.len(), 6 | 9)
            && header[..6]
                == [
                    "arch",
                    "selector",
                    "status",
                    "return_code",
                    "duration_s",
                    "log"
                ]
            && (header.len() == 6 || header[6..] == ["recovery_of", "ltp_outcomes", "ltp_errors"]),
        "invalid results.csv header"
    );
    for (i, row) in rows.enumerate() {
        let line = i + 2;
        ensure!(
            row.len() == header.len(),
            "invalid results.csv record {line}"
        );
        let [arch, selector, status, code, _, path, ..] = row.as_slice() else {
            anyhow::bail!("invalid results.csv record {line}");
        };
        ensure!(
            matches!(arch.as_str(), "rv" | "la"),
            "invalid arch at record {line}"
        );
        let mut expected = Expected::new();
        if let Some(rest) = selector
            .strip_prefix("ltp-batch:")
            .or_else(|| selector.strip_prefix("ltp:"))
        {
            let (libc, names) = rest.split_once(':').context("invalid LTP selector")?;
            ensure!(
                matches!(libc, "musl" | "glibc") && names.split(',').all(|n| !n.is_empty()),
                "invalid selector {selector}"
            );
            expected.insert(libc.into(), names.split(',').map(str::to_owned).collect());
        }
        if status != "finished" || code != "0" {
            run.errors.push(format!(
                "results.csv record {line}: {arch} {selector} {status} rc={code}"
            ));
        }
        let recorded = if row.len() == 9 && !row[7].is_empty() {
            Some(
                serde_json::from_str::<Vec<Value>>(&row[7])
                    .with_context(|| format!("results.csv record {line}: ltp_outcomes"))?,
            )
        } else {
            None
        };
        let record_metadata = |run: &mut Run, key: &str| {
            if row.len() == 9 {
                if !row[6].is_empty() {
                    run.summary["recovery_of"][key] = row[6].clone().into();
                }
                if !row[8].is_empty() {
                    run.errors
                        .push(format!("results.csv record {line}: {}", row[8]));
                }
            }
        };
        if path.is_empty() {
            record_metadata(run, selector);
            if status.starts_with("not_run") || status == "launch_error" {
                if !expected.is_empty() {
                    let start = run.attempts.len();
                    parse_log(run, arch, "", &expected, b"");
                    if let Some(recorded) = &recorded
                        && outcomes_conflict(recorded, &run.attempts[start..])
                    {
                        run.errors
                            .push(format!("results.csv record {line}: outcome conflict"));
                    }
                }
            } else {
                run.errors
                    .push(format!("missing shard log at record {line}"));
                if !expected.is_empty()
                    && let Some(recorded) = recorded
                {
                    missing_log_attempts(run, arch, "", &expected, &recorded, line);
                }
            }
            continue;
        }
        let log = path.rsplit('/').next().unwrap();
        ensure!(
            !path.split('/').any(|p| p == "..")
                && (!path.contains('/') || path.starts_with('/'))
                && log.ends_with(".log"),
            "unsafe shard log: {path}"
        );
        if run.files.contains_key(log) {
            run.errors.push(format!("duplicate shard log: {log}"));
            continue;
        }
        record_metadata(run, log);
        if let Some(raw) = read(run, log)? {
            if !expected.is_empty() {
                let start = run.attempts.len();
                parse_log(run, arch, log, &expected, &raw);
                if let Some(recorded) = recorded
                    && outcomes_conflict(&recorded, &run.attempts[start..])
                {
                    run.errors
                        .push(format!("results.csv record {line}: outcome conflict"));
                }
            }
        } else {
            run.errors.push(format!("missing {log}"));
            if !expected.is_empty()
                && let Some(recorded) = recorded
            {
                missing_log_attempts(run, arch, log, &expected, &recorded, line);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn guest_identity_uses_raw_evidence_not_directory() -> Result<()> {
        let a = tempdir()?;
        let b = tempdir()?;
        for dir in [a.path(), b.path()] {
            fs::write(dir.join("manifest.json"), br#"{"arch":"rv","run_id":"test","source_tree":"abc","source_verified":true,"replay":{"libc":"musl","cases":[]}}"#)?;
            fs::write(dir.join("rv.log"), b"RUN LTP CASE example\r\n\xff")?;
        }
        let first = load(a.path())?;
        assert_eq!(first.mode, "guest");
        assert!(first.attempts.is_empty());
        assert!(first.source_verified);
        assert_eq!(first.id, "test");
        assert_eq!(first.fingerprint, load(b.path())?.fingerprint);
        fs::write(b.path().join("combined.patch"), b"new patch")?;
        let second = load(b.path())?;
        assert_eq!(first.id, second.id);
        assert_ne!(first.fingerprint, second.fingerprint);
        Ok(())
    }

    #[test]
    fn dirty_legacy_source_and_missing_log_are_unknown() -> Result<()> {
        let d = tempdir()?;
        fs::write(d.path().join("manifest.json"), br#"{"arch":"la","revision":"1a03b9a5010e42cf9b9accb849f7f9feb91e19ea","untracked":[],"included":[],"patches":[],"replay":{"libc":"glibc","cases":["A.sh","A.sh"]}}"#)?;
        fs::write(d.path().join("combined.patch"), b"diff")?;
        let run = load(d.path())?;
        assert_eq!(run.mode, "runner");
        assert!(run.tree.is_none() && !run.source_verified);
        assert!(run.errors.iter().any(|s| s.contains("missing la.log")));
        assert!(run.attempts.is_empty());
        Ok(())
    }

    const HEADER: &str = "arch,selector,status,return_code,duration_s,log\r\n";

    #[test]
    fn recovered_shard_preserves_source_and_rejects_false_exit() -> Result<()> {
        let d = tempdir()?;
        fs::write(
            d.path().join("results.csv"),
            format!(
                "{},recovery_of,ltp_outcomes,ltp_errors\nrv,ltp-batch:musl:a,finished,0,1,a.log,\
                 old.log:1,[0],\n",
                HEADER.trim()
            ),
        )?;
        fs::write(
            d.path().join("a.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 1\n",
        )?;
        let run = load(d.path())?;
        assert_eq!(run.summary["recovery_of"]["a.log"], "old.log:1");
        assert!(run.errors.iter().any(|s| s.contains("outcome conflict")));
        Ok(())
    }

    #[test]
    fn summary_counts_do_not_supply_missing_names() -> Result<()> {
        let d = tempdir()?;
        fs::write(d.path().join("manifest.json"), br#"{"arch":"rv"}"#)?;
        fs::write(d.path().join("summary.json"), br#"{"mode":"full","complete":true,"ltp":{"musl":{"expected":2820,"started":0,"statuses":0}}}"#)?;
        fs::write(d.path().join("rv.log"), b"")?;
        let run = load(d.path())?;
        assert!(run.attempts.is_empty());
        assert_eq!(run.summary["ltp"]["musl"]["expected"], 2820);
        assert!(run.errors.iter().any(|s| s.contains("summary conflict")));
        Ok(())
    }

    #[test]
    fn shard_batch_keeps_positions_and_maps_container_log() -> Result<()> {
        let d = tempdir()?;
        fs::write(
            d.path().join("results.csv"),
            format!(
                "{HEADER}rv,\"ltp-batch:musl:A.sh,b_64,A.sh\",timeout,124,1,\"/test-results/old/a,\
                 \"\"b.log\"\r\nla,ltp:glibc:c,not_run_resource_guard,,0,"
            ),
        )?;
        fs::write(d.path().join("a,\"b.log"), b"")?;
        let run = load(d.path())?;
        assert_eq!(run.mode, "shards");
        assert_eq!(run.files["a,\"b.log"], sha256(b""));
        assert_eq!(
            run.attempts
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["A.sh", "b_64", "A.sh", "c"]
        );
        assert!(run.errors.iter().any(|s| s.contains("resource_guard")));
        Ok(())
    }

    #[test]
    fn replay_disk_must_match_collected_fingerprint() -> Result<()> {
        let d = tempdir()?;
        let image = b"replay-image-original";
        let hash = sha256(image);
        fs::write(d.path().join("replay.img"), image)?;
        fs::write(
            d.path().join("manifest.json"),
            format!(
                r#"{{"arch":"rv","run_id":"replay","mode":"runner","revision":"{}",
                 "source_tree":"tree","source_verified":true,
                 "runner_sha256":"{hash}",
                 "runner_source_sha256":"8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3",
                 "replay":{{"libc":"musl","cases":["a"]}},
                 "expected":{{"musl":["a"]}},
                 "extra_disk":"/test-results/replay.img",
                 "extra_disk_sha256":"{hash}","environment":{{"SNAPSHOT":"y"}}}}"#,
                "f".repeat(40)
            ),
        )?;
        fs::write(
            d.path().join("summary.json"),
            br#"{"mode":"runner","complete":true}"#,
        )?;
        fs::write(
            d.path().join("rv.log"),
            "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE a\na.c:1: TPASS: ok\n\
             FAIL LTP CASE a : 0\n#### OS COMP TEST GROUP END ltp-musl ####\n",
        )?;
        let ok = load(d.path())?;
        assert!(ok.errors.is_empty(), "{:?}", ok.errors);
        assert_eq!(ok.attempts.len(), 1);
        assert_eq!(ok.files["replay.img"], hash);
        assert_eq!(ok.attempts[0].outcome(), "passing");

        fs::write(d.path().join("replay.img"), b"changed replay")?;
        let changed = load(d.path())?;
        assert!(
            changed
                .errors
                .iter()
                .any(|s| s.contains("replay disk conflict")),
            "{:?}",
            changed.errors
        );
        assert_eq!(changed.attempts.len(), 1);

        fs::remove_file(d.path().join("replay.img"))?;
        let missing = load(d.path())?;
        assert!(
            missing.errors.iter().any(|s| s == "missing replay.img"),
            "{:?}",
            missing.errors
        );
        assert_eq!(missing.attempts.len(), 1);
        Ok(())
    }

    #[test]
    fn full_runner_disk_is_not_an_archived_replay() {
        let mut run = Run {
            manifest: serde_json::json!({
                "mode": "full", "extra_disk": "target/runner/rv/disk.img",
                "extra_disk_sha256": sha256(b"runner")
            }),
            ..Default::default()
        };
        check_replay_disk(&mut run, &Value::Null);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
    }

    #[test]
    fn legacy_replay_without_fingerprint_keeps_observation_but_blocks_admission() -> Result<()> {
        let d = tempdir()?;
        fs::write(d.path().join("replay.img"), b"image")?;
        fs::write(
            d.path().join("manifest.json"),
            br#"{"arch":"rv","run_id":"legacy","mode":"runner",
             "revision":"1a03b9a5010e42cf9b9accb849f7f9feb91e19ea",
             "replay":{"libc":"musl","cases":["a"]},"expected":{"musl":["a"]}}"#,
        )?;
        fs::write(
            d.path().join("summary.json"),
            br#"{"mode":"runner","complete":true}"#,
        )?;
        fs::write(
            d.path().join("rv.log"),
            "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE a\na.c:1: TPASS: ok\n\
             FAIL LTP CASE a : 0\n#### OS COMP TEST GROUP END ltp-musl ####\n",
        )?;
        let run = load(d.path())?;
        assert_eq!(run.attempts.len(), 1);
        assert_eq!(run.attempts[0].count("TPASS"), 1);
        assert_eq!(run.attempts[0].outcome(), "cleanup_unknown");
        assert!(!run.source_verified);
        assert!(
            run.errors.iter().any(|s| {
                s.contains("replay disk unverified") && s.contains("extra_disk_sha256")
            }),
            "{:?}",
            run.errors
        );
        Ok(())
    }

    #[test]
    fn missing_shard_log_keeps_csv_outcomes_recovery_and_unverifiable_assertions() -> Result<()> {
        let d = tempdir()?;
        let outcomes = serde_json::json!([0, "unfinished", "not_started"]).to_string();
        let fields = [
            "rv",
            "ltp-batch:musl:a,b,c",
            "timeout",
            "124",
            "1",
            "missing.log",
            "old.log:2",
            outcomes.as_str(),
            "runner error",
        ];
        let encoded = fields
            .iter()
            .map(|field| {
                if field.contains([',', '"']) {
                    format!("\"{}\"", field.replace('"', "\"\""))
                } else {
                    (*field).to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        fs::write(
            d.path().join("results.csv"),
            format!(
                "arch,selector,status,return_code,duration_s,log,recovery_of,ltp_outcomes,\
                 ltp_errors\r\n{encoded}\r\n"
            ),
        )?;
        let run = load(d.path())?;
        assert_eq!(run.summary["recovery_of"]["missing.log"], "old.log:2");
        assert!(run.attempts[1].errors[0].contains("unfinished"));
        assert!(run.attempts[2].errors[0].contains("not_started"));
        assert_eq!(
            run.attempts
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(
            run.attempts.iter().map(|a| a.exit).collect::<Vec<_>>(),
            [Some(0), None, None]
        );
        assert!(
            run.errors.iter().any(|s| s == "missing missing.log"),
            "{:?}",
            run.errors
        );
        assert!(
            run.errors.iter().any(|s| s.contains("runner error")),
            "{:?}",
            run.errors
        );
        assert!(
            run.errors.iter().any(|s| s.contains("rc=124")),
            "{:?}",
            run.errors
        );
        for attempt in &run.attempts {
            assert!(attempt.assertions.is_empty());
            assert_eq!(attempt.cleaned, None);
            assert_eq!(attempt.outcome(), "conflict");
            assert!(
                attempt.errors.iter().any(|s| s.contains("unverifiable")),
                "{:?}",
                attempt.errors
            );
        }
        Ok(())
    }

    #[test]
    fn unstarted_shard_without_log_keeps_recovery_and_cannot_pass() -> Result<()> {
        let d = tempdir()?;
        fs::write(
            d.path().join("results.csv"),
            "arch,selector,status,return_code,duration_s,log,recovery_of,ltp_outcomes,\
             ltp_errors\r\nla,ltp-batch:glibc:c,not_run_resource_guard,,0,,old.log:2,,\r\n",
        )?;
        let run = load(d.path())?;
        assert_eq!(run.summary["recovery_of"]["ltp-batch:glibc:c"], "old.log:2");
        assert_eq!(run.attempts.len(), 1);
        assert_eq!(run.attempts[0].name, "c");
        assert_eq!(run.attempts[0].outcome(), "not_run");
        Ok(())
    }

    #[test]
    fn rejects_unsafe_and_malformed_csv() -> Result<()> {
        let d = tempdir()?;
        #[cfg(unix)]
        std::os::unix::fs::symlink("results.csv", d.path().join("link.log"))?;
        for path in [
            "../outside.log",
            "/test-results/../bad.log",
            "\"unclosed.log",
            #[cfg(unix)]
            "link.log",
        ] {
            fs::write(
                d.path().join("results.csv"),
                format!("{HEADER}rv,ltp:musl:a,finished,0,1,{path}"),
            )?;
            assert!(load(d.path()).is_err(), "{path}");
        }
        Ok(())
    }
}
