use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::{
    import::csv_rows,
    shard_plan::{Shard, interleave_shards, ltp_batches, ltp_selector_parts},
};

static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;]*m").unwrap());
static LINE_BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r\n|\r|\n").unwrap());
static LTP_MARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"RUN LTP CASE (\S+)|(?:END|FAIL) LTP CASE (\S+)\s*:\s*(-?\d{1,3})\s*$|(?:RUN|END|FAIL|TIMEOUT) LTP CASE\b",
    )
    .unwrap()
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LtpOutcome {
    NotStarted,
    Unfinished,
    Exit(i32),
}

impl serde::Serialize for LtpOutcome {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::NotStarted => serializer.serialize_str("not_started"),
            Self::Unfinished => serializer.serialize_str("unfinished"),
            Self::Exit(code) => serializer.serialize_i32(*code),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LtpCoverage {
    pub outcomes: Vec<LtpOutcome>,
    pub errors: Vec<String>,
    /// Structural marker conflicts that make the log unsafe to resume from.
    pub conflicts: Vec<String>,
}

impl LtpCoverage {
    pub fn missing(&self) -> Vec<usize> {
        self.outcomes
            .iter()
            .enumerate()
            .filter_map(|(i, outcome)| (*outcome == LtpOutcome::NotStarted).then_some(i))
            .collect()
    }
}

fn truncate_line(line: &str) -> String {
    line.trim().chars().take(200).collect()
}

fn read_original_log(path: &Path) -> Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("missing original log: {}", path.display()))?;
    ensure!(
        metadata.is_file(),
        "not a regular original log: {}",
        path.display()
    );
    fs::read(path).with_context(|| format!("unreadable original log: {}", path.display()))
}

/// Parse LTP case markers from raw log bytes.
pub fn check_ltp_bytes(cases: &[String], raw: &[u8]) -> LtpCoverage {
    let mut pending = BTreeMap::<String, VecDeque<usize>>::new();
    for (index, case) in cases.iter().enumerate() {
        pending.entry(case.clone()).or_default().push_back(index);
    }
    let mut coverage = LtpCoverage {
        outcomes: vec![LtpOutcome::NotStarted; cases.len()],
        errors: Vec::new(),
        conflicts: Vec::new(),
    };
    let mut active = None::<usize>;
    let mut count = 0usize;
    let text = String::from_utf8_lossy(raw);
    for raw_line in LINE_BREAK.split(&text) {
        let cleaned = ANSI.replace_all(raw_line, "");
        let line = cleaned.as_ref();
        if line.contains("panicked at")
            || line.contains("No LTP case named")
            || line.contains("LTP runner stopped")
        {
            coverage.errors.push(truncate_line(line));
        }
        if !line.contains("LTP CASE") {
            continue;
        }
        for caps in LTP_MARKER.captures_iter(line) {
            let run = caps.get(1).map(|m| m.as_str());
            let end = caps.get(2).map(|m| m.as_str());
            let status = caps.get(3).map(|m| m.as_str());
            if let Some(run) = run {
                if let Some(open) = active {
                    coverage
                        .errors
                        .push(format!("missing END #{} {}", open + 1, cases[open]));
                    coverage.conflicts.push(format!(
                        "overlapping RUN #{} {}",
                        open + 1,
                        cases[open]
                    ));
                }
                let slot = pending.get_mut(run).and_then(VecDeque::pop_front);
                let Some(index) = slot else {
                    coverage.errors.push(format!("unexpected RUN {run}"));
                    coverage.conflicts.push(format!("unexpected RUN {run}"));
                    active = None;
                    continue;
                };
                if index != count {
                    coverage
                        .errors
                        .push(format!("out of order RUN #{} {run}", index + 1));
                    coverage
                        .conflicts
                        .push(format!("out of order RUN #{} {run}", index + 1));
                }
                count += 1;
                active = Some(index);
                coverage.outcomes[index] = LtpOutcome::Unfinished;
            } else if let (Some(end), Some(status)) = (end, status) {
                if active.is_some_and(|open| cases[open] == end) {
                    let open = active.unwrap();
                    let code = status
                        .parse::<i32>()
                        .expect("marker regex only accepts bounded integers");
                    coverage.outcomes[open] = LtpOutcome::Exit(code);
                    active = None;
                } else {
                    coverage
                        .errors
                        .push(format!("unexpected END {end} : {status}"));
                    coverage.conflicts.push(format!("unexpected END {end}"));
                }
            } else {
                coverage
                    .errors
                    .push(format!("invalid marker: {}", truncate_line(line)));
                // The Runner emits a TIMEOUT line for a currently active case.
                // Other malformed markers make marker attribution ambiguous.
                if !(active.is_some() && line.contains("TIMEOUT LTP CASE")) {
                    coverage
                        .conflicts
                        .push(format!("invalid marker: {}", truncate_line(line)));
                }
            }
        }
    }
    if let Some(active) = active {
        coverage
            .errors
            .push(format!("missing END #{} {}", active + 1, cases[active]));
    }
    for i in coverage.missing() {
        coverage
            .errors
            .push(format!("missing RUN #{} {}", i + 1, cases[i]));
    }
    coverage
}

pub fn check_ltp(cases: &[String], log: Option<&Path>) -> Result<LtpCoverage> {
    match log {
        None => Ok(check_ltp_bytes(cases, b"")),
        Some(path) => Ok(check_ltp_bytes(cases, &read_original_log(path)?)),
    }
}

fn short_hash(input: &str, length: usize) -> String {
    let digest = format!("{:x}", Sha256::digest(input.as_bytes()));
    digest[..length].to_owned()
}

fn recovered_ltp_task(
    source: &Shard,
    libc: &str,
    case: &str,
    index: usize,
    missing_log_name: &str,
) -> Result<Shard> {
    let origin = format!("{missing_log_name}:{index}");
    let label = format!("{}-recovery-{}", source.arch, short_hash(&origin, 16));
    Ok(Shard {
        arch: source.arch.clone(),
        selector: format!("ltp-batch:{libc}:{case}"),
        log: PathBuf::from(format!("{label}.log")),
        recovery_of: origin,
    })
}

fn shard_log_path(evidence_dir: &Path, log: &Path) -> Result<PathBuf> {
    ensure!(
        !log.is_absolute(),
        "shard log must be relative to the evidence directory: {}",
        log.display()
    );
    ensure!(
        log.components()
            .all(|component| matches!(component, Component::Normal(_))),
        "unsafe relative shard log: {}",
        log.display()
    );
    Ok(evidence_dir.join(log))
}

fn source_log_name(task: &Shard) -> Result<String> {
    task.log
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && name.ends_with(".log"))
        .map(str::to_owned)
        .with_context(|| format!("invalid shard log name: {}", task.log.display()))
}

/// Split unstarted LTP cases from a partially started task into singleton
/// recovery requests. A completely unstarted task is preserved for explicit
/// recovery instead of being requeued automatically.
pub fn unstarted_ltp_tasks(
    task: &Shard,
    evidence_dir: &Path,
    missing: Option<&[usize]>,
) -> Result<Vec<Shard>> {
    let Some((libc, cases)) = ltp_selector_parts(&task.selector) else {
        return Ok(Vec::new());
    };
    let missing = match missing {
        Some(missing) => {
            for &index in missing {
                ensure!(
                    index < cases.len(),
                    "missing LTP index {index} out of range for {}",
                    task.selector
                );
            }
            missing.to_vec()
        }
        None => {
            let path = shard_log_path(evidence_dir, &task.log)?;
            let coverage = check_ltp(&cases, Some(&path))?;
            ensure!(
                coverage.conflicts.is_empty(),
                "conflicting LTP log {}: {}",
                path.display(),
                coverage.conflicts.join("; ")
            );
            coverage.missing()
        }
    };
    if missing.len() == cases.len() {
        return Ok(Vec::new());
    }
    let log_name = source_log_name(task)?;
    let mut tasks = Vec::with_capacity(missing.len());
    for index in missing {
        tasks.push(recovered_ltp_task(
            task,
            &libc,
            &cases[index],
            index,
            &log_name,
        )?);
    }
    Ok(tasks)
}

fn log_basename(field: &str) -> Result<&str> {
    ensure!(!field.is_empty(), "empty shard log path");
    ensure!(
        !field.split('/').any(|part| part == ".."),
        "unsafe shard log: {field}"
    );
    let name = Path::new(field)
        .file_name()
        .and_then(|name| name.to_str())
        .with_context(|| format!("invalid shard log path: {field}"))?;
    ensure!(
        !name.is_empty() && name.ends_with(".log"),
        "unsafe shard log: {field}"
    );
    Ok(name)
}

fn resolve_csv_log(evidence_dir: &Path, field: &str) -> Result<Option<PathBuf>> {
    if field.is_empty() {
        return Ok(None);
    }
    let name = log_basename(field)?;
    Ok(Some(evidence_dir.join(name)))
}

fn available_cases(available: &[Shard], arch: &str, libc: &str) -> BTreeSet<String> {
    let mut cases = BTreeSet::new();
    for shard in available {
        if shard.arch != arch {
            continue;
        }
        if let Some((shard_libc, names)) = ltp_selector_parts(&shard.selector)
            && shard_libc == libc
        {
            cases.extend(names);
        }
    }
    cases
}

fn validate_resume_selector(arch: &str, selector: &str, available: &[Shard]) -> Result<()> {
    if available
        .iter()
        .any(|shard| shard.arch == arch && shard.selector == selector)
    {
        return Ok(());
    }
    let Some((libc, cases)) = ltp_selector_parts(selector) else {
        bail!("Cannot resume unknown shard: {arch} {selector}");
    };
    let known = available_cases(available, arch, &libc);
    let unknown: Vec<&String> = cases.iter().filter(|case| !known.contains(*case)).collect();
    if !unknown.is_empty() {
        let preview = unknown
            .iter()
            .take(5)
            .map(|case| case.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        bail!("Cannot resume LTP case(s) missing from {arch}/{libc} image: {preview}");
    }
    Ok(())
}

struct Resolver<'a> {
    available: &'a [Shard],
    used: BTreeSet<usize>,
}

impl<'a> Resolver<'a> {
    fn new(available: &'a [Shard]) -> Self {
        Self {
            available,
            used: BTreeSet::new(),
        }
    }

    fn task_for_resume(
        &mut self,
        arch: &str,
        selector: &str,
        log_hint: Option<&str>,
    ) -> Result<Shard> {
        let candidates: Vec<usize> = self
            .available
            .iter()
            .enumerate()
            .filter(|(_, shard)| shard.arch == arch && shard.selector == selector)
            .map(|(index, _)| index)
            .collect();
        if !candidates.is_empty() {
            let hinted = log_hint.and_then(|hint| {
                candidates.iter().copied().find(|&index| {
                    self.available[index]
                        .log
                        .file_name()
                        .and_then(|name| name.to_str())
                        == Some(hint)
                })
            });
            let chosen = hinted
                .or_else(|| {
                    candidates
                        .iter()
                        .copied()
                        .find(|index| !self.used.contains(index))
                })
                .unwrap_or(candidates[0]);
            self.used.insert(chosen);
            let mut shard = self.available[chosen].clone();
            shard.recovery_of.clear();
            return Ok(shard);
        }

        let (libc, cases) = ltp_selector_parts(selector)
            .with_context(|| format!("Cannot resume unknown shard: {arch} {selector}"))?;
        let known = available_cases(self.available, arch, &libc);
        let unknown: Vec<&String> = cases.iter().filter(|case| !known.contains(*case)).collect();
        if !unknown.is_empty() {
            let preview = unknown
                .iter()
                .take(5)
                .map(|case| case.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            bail!("Cannot resume LTP case(s) missing from {arch}/{libc} image: {preview}");
        }
        let label = format!("{arch}-ltp-{libc}-resume-{}", short_hash(selector, 12));
        Ok(Shard {
            arch: arch.to_owned(),
            selector: selector.to_owned(),
            log: PathBuf::from(format!("{label}.log")),
            recovery_of: String::new(),
        })
    }
}

#[derive(Clone)]
struct RowInfo {
    line: usize,
    arch: String,
    selector: String,
    status: String,
    log_name: String,
    csv_log: Option<String>,
    origin: String,
    origin_source: Option<(String, usize)>,
    parts: Option<(String, Vec<String>)>,
    missing: Vec<usize>,
}

fn parse_origin(origin: &str) -> Result<(String, usize)> {
    let (name, index) = origin
        .rsplit_once(':')
        .with_context(|| format!("invalid recovery origin: {origin}"))?;
    ensure!(
        !name.is_empty()
            && log_basename(name).is_ok()
            && Path::new(name).file_name() == Some(std::ffi::OsStr::new(name)),
        "unsafe recovery origin: {origin}"
    );
    ensure!(
        !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()),
        "invalid recovery origin index: {origin}"
    );
    let index = index
        .parse::<usize>()
        .with_context(|| format!("invalid recovery origin index: {origin}"))?;
    Ok((name.to_owned(), index))
}

fn read_results_table(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let bytes = fs::read(path).with_context(|| path.display().to_string())?;
    let text = std::str::from_utf8(&bytes).context("results CSV is not valid UTF-8")?;
    let mut rows = csv_rows(text)?.into_iter();
    let header = rows.next().context("empty resume results CSV")?;
    let rows = rows.collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        ensure!(
            row.len() == header.len(),
            "invalid resume results CSV record {}",
            i + 2
        );
    }
    Ok((header, rows))
}

fn reconcile_request_plan(
    requests: &[Shard],
    arches: &[String],
    rows: Vec<RowInfo>,
) -> Result<Vec<RowInfo>> {
    let mut matched = vec![false; rows.len()];
    let mut ordered_indices = Vec::new();
    let mut seen_plan_logs = BTreeSet::new();
    let mut missing = Vec::new();
    let mut by_request = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        let key = (
            row.arch.as_str(),
            row.selector.as_str(),
            row.origin.as_str(),
            row.csv_log.as_deref(),
        );
        by_request
            .entry(key)
            .or_insert_with(VecDeque::new)
            .push_back(index);
    }
    for (position, request) in requests.iter().enumerate() {
        if !arches.iter().any(|arch| arch == &request.arch) {
            continue;
        }
        let expected_log = request
            .log
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .with_context(|| {
                format!(
                    "original request #{} has an invalid log path: {}",
                    position + 1,
                    request.log.display()
                )
            })?;
        ensure!(
            seen_plan_logs.insert((request.arch.clone(), expected_log.to_owned())),
            "original request #{} duplicates log {} in the request plan",
            position + 1,
            expected_log
        );
        let index = [Some(expected_log), None].into_iter().find_map(|log| {
            let key = (
                request.arch.as_str(),
                request.selector.as_str(),
                request.recovery_of.as_str(),
                log,
            );
            by_request.get_mut(&key)?.pop_front()
        });
        if let Some(index) = index {
            matched[index] = true;
            ordered_indices.push(index);
        } else {
            missing.push(format!(
                "#{} ({} {} {})",
                position + 1,
                request.arch,
                request.selector,
                request.log.display()
            ));
        }
    }
    ensure!(
        missing.is_empty(),
        "results.csv is missing records for {} original request(s); outcome is unknown and refusing unsafe resume: {}",
        missing.len(),
        missing.join("; ")
    );
    for (index, row) in rows.iter().enumerate() {
        if matched[index] {
            continue;
        }
        let Some((origin_name, _)) = &row.origin_source else {
            bail!(
                "results.csv record {} ({} {}) does not match any original request; outcome is unknown and refusing unsafe resume",
                row.line,
                row.arch,
                row.selector
            );
        };
        let source_present = rows
            .iter()
            .any(|candidate| candidate.arch == row.arch && candidate.log_name == *origin_name);
        ensure!(
            source_present,
            "results.csv record {} ({} {}): recovery origin {} has no source record and is not part of the original request plan; outcome is unknown",
            row.line,
            row.arch,
            row.selector,
            row.origin
        );
    }
    let mut ordered = Vec::with_capacity(rows.len());
    for &index in &ordered_indices {
        ordered.push(rows[index].clone());
    }
    for (index, row) in rows.into_iter().enumerate() {
        if !matched[index] {
            ordered.push(row);
        }
    }
    Ok(ordered)
}

/// Select the requests to resume from an existing shard `results.csv`.
///
/// `available` is the complete shard manifest supplied by the caller, and
/// `requests` is the immutable request plan recorded in the original run's
/// manifest. Every planned request position must be accounted for in the CSV.
/// Original logs must be present beside the CSV, including for copied runs.
pub fn select_resume_tasks(
    available: &[Shard],
    arches: &[String],
    results_csv: &Path,
    requests: &[Shard],
    batch_size: usize,
) -> Result<Vec<Shard>> {
    ensure!(batch_size > 0, "batch size must be positive");
    let evidence_dir = results_csv
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let (header, raw_rows) = read_results_table(results_csv)?;
    let mut columns = BTreeMap::<&str, usize>::new();
    for (index, name) in header.iter().enumerate() {
        ensure!(
            columns.insert(name.as_str(), index).is_none(),
            "duplicate results CSV column: {name}"
        );
    }
    let column = |name: &str| columns.get(name).copied();
    let arch_col = column("arch").context("Invalid resume results CSV: missing arch column")?;
    let selector_col =
        column("selector").context("Invalid resume results CSV: missing selector column")?;
    let status_col =
        column("status").context("Invalid resume results CSV: missing status column")?;
    let log_col = column("log").context("Invalid resume results CSV: missing log column")?;
    let origin_col = column("recovery_of").context(
        "Invalid resume results CSV: missing recovery_of column; legacy CSV remains history-only and cannot be resumed safely",
    )?;
    let outcomes_col = column("ltp_outcomes");
    let errors_col = column("ltp_errors");

    let mut rows = Vec::<RowInfo>::new();
    for (row_index, raw) in raw_rows.iter().enumerate() {
        let line = row_index + 2;
        let arch = raw[arch_col].clone();
        if !arches.iter().any(|candidate| candidate == &arch) {
            continue;
        }
        let selector = raw[selector_col].clone();
        let status = raw[status_col].clone();
        let log_field = raw[log_col].as_str();
        validate_resume_selector(&arch, &selector, available)?;
        let parts = ltp_selector_parts(&selector);
        let raw_origin = raw[origin_col].as_str();

        let ignored_log = status.starts_with("not_run") || status == "launch_error";
        let field_log_name = if log_field.is_empty() {
            None
        } else {
            Some(log_basename(log_field)?.to_owned())
        };

        let Some((libc, cases)) = parts.clone() else {
            if !raw_origin.is_empty() {
                bail!("results.csv record {line}: recovery_of on non-LTP shard");
            }
            rows.push(RowInfo {
                line,
                arch,
                selector,
                status,
                log_name: String::new(),
                csv_log: field_log_name,
                origin: String::new(),
                origin_source: None,
                parts: None,
                missing: Vec::new(),
            });
            continue;
        };

        let mut log_name = String::new();
        let missing = if ignored_log {
            if let Some(col) = outcomes_col {
                ensure!(
                    raw[col].is_empty(),
                    "results.csv record {line}: outcome conflict for unstarted shard"
                );
            }
            if let Some(col) = errors_col {
                ensure!(
                    raw[col].is_empty(),
                    "results.csv record {line}: LTP error conflict for unstarted shard"
                );
            }
            (0..cases.len()).collect::<Vec<_>>()
        } else {
            let path = resolve_csv_log(evidence_dir, log_field)?.with_context(|| {
                format!("results.csv record {line}: missing original log for {arch} {selector}")
            })?;
            log_name = field_log_name
                .clone()
                .or_else(|| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map(str::to_owned)
                })
                .context("missing shard log name")?;
            let coverage = check_ltp(&cases, Some(&path)).with_context(|| {
                format!(
                    "results.csv record {line}: cannot verify original log {}",
                    path.display()
                )
            })?;
            ensure!(
                coverage.conflicts.is_empty(),
                "results.csv record {line}: conflicting LTP log {}: {}",
                path.display(),
                coverage.conflicts.join("; ")
            );
            if let Some(col) = outcomes_col {
                let recorded: serde_json::Value = serde_json::from_str(&raw[col])
                    .with_context(|| format!("results.csv record {line}: ltp_outcomes"))?;
                let expected = serde_json::to_value(&coverage.outcomes)?;
                ensure!(
                    recorded == expected,
                    "results.csv record {line}: outcome conflict"
                );
            }
            if let Some(col) = errors_col {
                ensure!(
                    raw[col] == coverage.errors.join("; "),
                    "results.csv record {line}: LTP error conflict"
                );
            }
            coverage.missing()
        };

        let origin = raw_origin.to_owned();
        let origin_source = if origin.is_empty() {
            None
        } else {
            let parsed =
                parse_origin(&origin).with_context(|| format!("results.csv record {line}"))?;
            ensure!(
                cases.len() == 1,
                "results.csv record {line}: recovery_of requires a singleton LTP shard"
            );
            Some(parsed)
        };
        rows.push(RowInfo {
            line,
            arch,
            selector,
            status,
            log_name,
            csv_log: field_log_name,
            origin,
            origin_source,
            parts: Some((libc, cases)),
            missing,
        });
    }

    let rows = reconcile_request_plan(requests, arches, rows)?;

    // Verify explicit recovery source relationships and reject conflicting
    // duplicate origins. Sources from an earlier run may be absent from this
    // CSV; those are retained as external origins.
    let mut seen_origins = BTreeMap::<(String, String), usize>::new();
    for (row_index, row) in rows.iter().enumerate() {
        let Some((origin_name, origin_index)) = &row.origin_source else {
            continue;
        };
        ensure!(
            seen_origins
                .insert((row.arch.clone(), row.origin.clone()), row.line)
                .is_none(),
            "results.csv record {}: duplicate recovery origin {}",
            row.line,
            row.origin
        );
        let Some((libc, cases)) = &row.parts else {
            bail!("recovery origin on non-LTP shard: {}", row.origin);
        };
        let case = &cases[0];
        let candidates: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(candidate_index, candidate)| {
                *candidate_index != row_index
                    && candidate.arch == row.arch
                    && candidate.log_name == *origin_name
            })
            .map(|(candidate_index, _)| candidate_index)
            .collect();
        if candidates.is_empty() {
            continue;
        }
        for candidate_index in candidates {
            let candidate = &rows[candidate_index];
            let Some((source_libc, source_cases)) = &candidate.parts else {
                bail!(
                    "results.csv record {}: recovery origin {} references a non-LTP source",
                    row.line,
                    row.origin
                );
            };
            ensure!(
                candidate.origin_source.is_none(),
                "results.csv record {}: recovery origin {} references another recovery row",
                row.line,
                row.origin
            );
            ensure!(
                source_libc == libc
                    && *origin_index < source_cases.len()
                    && source_cases[*origin_index] == *case,
                "results.csv record {}: recovery origin {} does not match source case",
                row.line,
                row.origin
            );
            ensure!(
                candidate.missing.contains(origin_index),
                "results.csv record {}: recovery origin {} was already started in source attempt",
                row.line,
                row.origin
            );
        }
    }

    let mut recovered = BTreeSet::<(String, String, String)>::new();
    for row in &rows {
        if row.origin_source.is_some() && row.missing.is_empty() {
            recovered.insert((row.arch.clone(), row.selector.clone(), row.origin.clone()));
        }
    }

    let mut resolver = Resolver::new(available);
    let mut row_tasks = Vec::with_capacity(rows.len());
    for row in &rows {
        let hint = (!row.log_name.is_empty()).then_some(row.log_name.as_str());
        row_tasks.push(resolver.task_for_resume(&row.arch, &row.selector, hint)?);
    }

    let mut queued = BTreeMap::<String, Vec<Shard>>::new();
    for arch in arches {
        queued.entry(arch.clone()).or_default();
    }
    for (row_index, row) in rows.iter().enumerate() {
        let base_task = row_tasks[row_index].clone();
        let Some((libc, cases)) = &row.parts else {
            if row.status != "finished" && row.status != "timeout" {
                queued.entry(row.arch.clone()).or_default().push(base_task);
            }
            continue;
        };
        if let Some((origin_name, _origin_index)) = &row.origin_source {
            if row.missing.is_empty() {
                continue;
            }
            let source_present = rows
                .iter()
                .any(|candidate| candidate.arch == row.arch && candidate.log_name == *origin_name);
            if source_present {
                // The non-recovery source row requeues this unstarted position
                // once, preserving the single request position.
                continue;
            }
            let mut task = base_task;
            task.recovery_of = row.origin.clone();
            queued.entry(row.arch.clone()).or_default().push(task);
            continue;
        }

        let remaining_indices: Vec<usize> = row
            .missing
            .iter()
            .copied()
            .filter(|&index| {
                let singleton = format!("ltp-batch:{libc}:{}", cases[index]);
                let origin = format!("{}:{index}", row.log_name);
                !recovered.contains(&(row.arch.clone(), singleton, origin))
            })
            .collect();
        if remaining_indices.is_empty() {
            continue;
        }
        let remaining: Vec<String> = remaining_indices
            .iter()
            .map(|&index| cases[index].clone())
            .collect();
        let limit = if remaining_indices.len() == cases.len() {
            batch_size
        } else {
            1
        };
        let batches = ltp_batches(libc, &remaining, limit)?;
        let mut cursor = 0usize;
        for batch in batches {
            let count = ltp_selector_parts(&batch)
                .map(|(_, names)| names.len())
                .context("invalid batch selector generated by ltp_batches")?;
            ensure!(
                cursor + count <= remaining_indices.len(),
                "batch partition does not match remaining LTP cases"
            );
            let indices = &remaining_indices[cursor..cursor + count];
            cursor += count;
            if batch == row.selector {
                queued
                    .entry(row.arch.clone())
                    .or_default()
                    .push(base_task.clone());
            } else {
                let mut task = resolver.task_for_resume(&row.arch, &batch, None)?;
                if limit == 1 && indices.len() == 1 {
                    ensure!(
                        !row.log_name.is_empty(),
                        "partial LTP recovery requires an original log"
                    );
                    task.recovery_of = format!("{}:{}", row.log_name, indices[0]);
                }
                queued.entry(row.arch.clone()).or_default().push(task);
            }
        }
        ensure!(
            cursor == remaining_indices.len(),
            "batch partition does not cover remaining LTP cases"
        );
    }
    Ok(interleave_shards(&queued))
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use tempfile::tempdir;

    use super::*;

    fn cases(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).into()).collect()
    }

    fn shard(arch: &str, selector: &str, log: &str) -> Shard {
        Shard {
            arch: arch.into(),
            selector: selector.into(),
            log: PathBuf::from(log),
            recovery_of: String::new(),
        }
    }

    fn write_csv(dir: &Path, header: &[&str], rows: &[Vec<&str>]) -> Result<PathBuf> {
        let path = dir.join("results.csv");
        let add_origin = !header.contains(&"recovery_of");
        let mut header = header.to_vec();
        if add_origin {
            header.push("recovery_of");
        }
        let mut out = String::new();
        out.push_str(&header.join(","));
        out.push('\n');
        for row in rows {
            let mut cells: Vec<String> = row
                .iter()
                .map(|cell| {
                    if cell.contains(&[',', '"', '\n'][..]) {
                        format!("\"{}\"", cell.replace('"', "\"\""))
                    } else {
                        (*cell).to_owned()
                    }
                })
                .collect();
            if add_origin {
                cells.push(String::new());
            }
            out.push_str(&cells.join(","));
            out.push('\n');
        }
        fs::write(&path, out)?;
        Ok(path)
    }

    #[test]
    fn markers_accept_new_and_legacy_end_lines() -> Result<()> {
        let dir = tempdir()?;
        let log = dir.path().join("batch.log");
        fs::write(
            &log,
            "RUN LTP CASE legacy\nFAIL LTP CASE legacy : 0\nRUN LTP CASE current\nEND LTP CASE \
             current : 139\n",
        )?;
        let coverage = check_ltp(&cases(&["legacy", "current"]), Some(&log))?;
        assert_eq!(
            coverage.outcomes,
            vec![LtpOutcome::Exit(0), LtpOutcome::Exit(139)]
        );
        assert!(coverage.errors.is_empty());
        assert!(coverage.conflicts.is_empty());
        Ok(())
    }

    #[test]
    fn order_extra_and_unpaired_markers_cannot_prove_coverage() -> Result<()> {
        let dir = tempdir()?;
        let path = dir.path().join("batch.log");
        let a = "RUN LTP CASE a\nEND LTP CASE a : 0\n";
        let b = a.replace("CASE a", "CASE b");
        for log in [
            format!("{b}{a}"),
            format!("{a}{a}"),
            format!("{a}{b}{a}"),
            format!("{a}{b}END LTP CASE b : 0\n"),
            format!("RUN LTP CASE a\n{b}"),
            format!("{a}{b}panicked at src/main.rs\n"),
            format!("{a}{b}FAIL LTP CASE b : invalid\n"),
            format!("{a}{b}TIMEOUT LTP CASE b\n"),
        ] {
            fs::write(&path, &log)?;
            let coverage = check_ltp(&cases(&["a", "b"]), Some(&path))?;
            assert!(!coverage.errors.is_empty(), "{log}");
        }
        fs::write(&path, format!("{a}{a}"))?;
        assert!(
            check_ltp(&cases(&["a", "a"]), Some(&path))?
                .errors
                .is_empty()
        );
        fs::write(&path, &b)?;
        assert_eq!(
            check_ltp(&cases(&["a", "a"]), Some(&path))?.missing(),
            vec![0, 1]
        );
        Ok(())
    }

    #[test]
    fn timed_out_batch_splits_unstarted_suffix_into_singletons() -> Result<()> {
        let dir = tempdir()?;
        let task = shard(
            "rv",
            "ltp-batch:musl:first,stuck,later,last",
            "rv-batch.log",
        );
        fs::write(
            dir.path().join("rv-batch.log"),
            "RUN LTP CASE first\nEND LTP CASE first : 0\nRUN LTP CASE stuck\n",
        )?;
        let tasks = unstarted_ltp_tasks(&task, dir.path(), None)?;
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.selector.as_str())
                .collect::<Vec<_>>(),
            ["ltp-batch:musl:later", "ltp-batch:musl:last"]
        );
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.recovery_of.as_str())
                .collect::<Vec<_>>(),
            ["rv-batch.log:2", "rv-batch.log:3"]
        );
        assert_ne!(tasks[0].log, tasks[1].log);
        assert!(tasks.iter().all(|t| t.log.parent() == Some(Path::new(""))));
        Ok(())
    }

    #[test]
    fn timeout_before_first_case_preserves_failed_attempt() -> Result<()> {
        let dir = tempdir()?;
        let dir_path = dir.path();
        fs::write(
            dir_path.join("boot.log"),
            "QEMU did not reach the LTP runner\n",
        )?;
        for cases in ["open10", "open10,openat01"] {
            let task = shard("la", &format!("ltp-batch:glibc:{cases}"), "boot.log");
            assert!(unstarted_ltp_tasks(&task, dir_path, None)?.is_empty());
        }
        Ok(())
    }

    #[test]
    fn resume_requeues_only_cases_not_started_in_timed_out_batch() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:first,stuck,later,last";
        fs::write(
            dir.path().join("batch.log"),
            "RUN LTP CASE first\nFAIL LTP CASE first : 0\nRUN LTP CASE stuck\n",
        )?;
        let available = vec![shard("rv", selector, "rv-ltp-musl-batch-0001.log")];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
            ],
            &[vec!["rv", selector, "timeout", "-15", "300.0", "batch.log"]],
        )?;
        let plan = vec![shard("rv", selector, "batch.log")];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.selector.as_str())
                .collect::<Vec<_>>(),
            ["ltp-batch:musl:later", "ltp-batch:musl:last"]
        );
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.recovery_of.as_str())
                .collect::<Vec<_>>(),
            ["batch.log:2", "batch.log:3"]
        );
        Ok(())
    }

    #[test]
    fn explicit_recovery_row_does_not_repeat_completed_singleton() -> Result<()> {
        let dir = tempdir()?;
        let batch = "ltp-batch:musl:first,second,third";
        fs::write(
            dir.path().join("batch.log"),
            "RUN LTP CASE first\nEND LTP CASE first : 0\n",
        )?;
        fs::write(
            dir.path().join("second.log"),
            "RUN LTP CASE second\nEND LTP CASE second : 0\n",
        )?;
        let available = vec![shard("rv", batch, "rv-ltp-musl-batch-0001.log")];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
                "recovery_of",
            ],
            &[
                vec!["rv", batch, "timeout", "-15", "300.0", "batch.log", ""],
                vec![
                    "rv",
                    "ltp-batch:musl:second",
                    "finished",
                    "0",
                    "6.0",
                    "second.log",
                    "batch.log:1",
                ],
            ],
        )?;
        let plan = vec![shard("rv", batch, "batch.log")];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.selector.as_str())
                .collect::<Vec<_>>(),
            ["ltp-batch:musl:third"]
        );
        Ok(())
    }

    #[test]
    fn resume_keeps_never_started_batch_batched() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:glibc:case01,case02,case03";
        let available = vec![shard("rv", selector, "rv-ltp-glibc-batch-0001.log")];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
            ],
            &[vec!["rv", selector, "not_run_resource_guard", "", "0", ""]],
        )?;
        let plan = vec![shard("rv", selector, "rv-ltp-glibc-batch-0001.log")];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].selector, selector);
        assert_eq!(tasks[0].log, PathBuf::from("rv-ltp-glibc-batch-0001.log"));
        Ok(())
    }

    #[test]
    fn resume_skips_finished_and_timed_out_scripts() -> Result<()> {
        let dir = tempdir()?;
        let available = vec![
            shard("rv", "musl:basic_testcode.sh", "rv-musl-basic.log"),
            shard("rv", "glibc:basic_testcode.sh", "rv-glibc-basic.log"),
        ];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
            ],
            &[
                vec!["rv", "musl:basic_testcode.sh", "finished", "0", "10.0", ""],
                vec!["rv", "glibc:basic_testcode.sh", "timeout", "-15", "5.0", ""],
            ],
        )?;
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &available, 32)?;
        assert!(tasks.is_empty());
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
            ],
            &[
                vec!["rv", "musl:basic_testcode.sh", "finished", "0", "10.0", ""],
                vec![
                    "rv",
                    "glibc:basic_testcode.sh",
                    "resource_guard",
                    "",
                    "5.0",
                    "",
                ],
            ],
        )?;
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &available, 32)?;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].selector, "glibc:basic_testcode.sh");
        assert_eq!(tasks[0].log, PathBuf::from("rv-glibc-basic.log"));
        Ok(())
    }

    #[test]
    fn repeated_unstarted_requests_keep_order_and_unique_logs() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:glibc:case01,case02,case03";
        let available = vec![shard("rv", selector, "rv-ltp-glibc-batch-0001.log")];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[
                vec!["rv", selector, "not_run_resource_guard", ""],
                vec!["rv", selector, "launch_error", ""],
            ],
        )?;
        let plan = vec![
            shard("rv", selector, "rv-ltp-glibc-batch-0001.log"),
            shard("rv", selector, "rv-ltp-glibc-batch-0002.log"),
        ];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 2)?;
        assert_eq!(tasks.len(), 4);
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.selector.as_str())
                .collect::<Vec<_>>(),
            [
                "ltp-batch:glibc:case01,case02",
                "ltp-batch:glibc:case03",
                "ltp-batch:glibc:case01,case02",
                "ltp-batch:glibc:case03"
            ]
        );
        let logs: BTreeSet<_> = tasks.iter().map(|t| t.log.clone()).collect();
        assert_eq!(logs.len(), tasks.len());
        assert!(logs.iter().all(|log| log.to_string_lossy().len() <= 255));
        Ok(())
    }

    #[test]
    fn outcome_and_error_conflicts_against_original_log_are_rejected() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a,b";
        fs::write(
            dir.path().join("batch.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 0\n",
        )?;
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let plan = vec![shard("rv", selector, "batch.log")];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
                "recovery_of",
                "ltp_outcomes",
                "ltp_errors",
            ],
            &[vec![
                "rv",
                selector,
                "timeout",
                "-15",
                "1",
                "batch.log",
                "",
                "[\"not_started\",\"not_started\"]",
                "missing RUN #2 b",
            ]],
        )?;
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32).is_err());

        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
                "recovery_of",
                "ltp_outcomes",
                "ltp_errors",
            ],
            &[vec![
                "rv",
                selector,
                "timeout",
                "-15",
                "1",
                "batch.log",
                "",
                "[0,\"not_started\"]",
                "missing RUN #2 b",
            ]],
        )?;
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].selector, "ltp-batch:musl:b");
        Ok(())
    }

    #[test]
    fn missing_or_conflicting_original_logs_are_rejected() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a,b";
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let header = [
            "arch",
            "selector",
            "status",
            "return_code",
            "duration_s",
            "log",
        ];
        let missing_plan = vec![shard("rv", selector, "missing.log")];
        let csv = write_csv(
            dir.path(),
            &header,
            &[vec!["rv", selector, "timeout", "-15", "1", "missing.log"]],
        )?;
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &missing_plan, 32).is_err());

        fs::write(
            dir.path().join("bad.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 0\nEND LTP CASE a : 0\n",
        )?;
        let bad_plan = vec![shard("rv", selector, "bad.log")];
        let csv = write_csv(
            dir.path(),
            &header,
            &[vec!["rv", selector, "timeout", "-15", "1", "bad.log"]],
        )?;
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &bad_plan, 32).is_err());

        let outside_plan = vec![shard("rv", selector, "outside.log")];
        let csv = write_csv(
            dir.path(),
            &header,
            &[vec![
                "rv",
                selector,
                "timeout",
                "-15",
                "1",
                "../outside.log",
            ]],
        )?;
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &outside_plan, 32).is_err());
        Ok(())
    }

    #[test]
    fn started_unfinished_positions_are_not_retried() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a,a";
        fs::write(dir.path().join("batch.log"), "RUN LTP CASE a\n")?;
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let csv = write_csv(
            dir.path(),
            &[
                "arch",
                "selector",
                "status",
                "return_code",
                "duration_s",
                "log",
            ],
            &[vec!["rv", selector, "timeout", "-15", "1", "batch.log"]],
        )?;
        let plan = vec![shard("rv", selector, "batch.log")];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        // The first RUN matched the first occurrence and remains unfinished;
        // only the second occurrence is resumed, with its own source origin.
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].selector, "ltp-batch:musl:a");
        assert_eq!(tasks[0].recovery_of, "batch.log:1");
        Ok(())
    }

    #[test]
    fn recovery_origin_mismatch_and_duplicates_are_rejected() -> Result<()> {
        let dir = tempdir()?;
        let parent = "ltp-batch:musl:a,b";
        fs::write(
            dir.path().join("parent.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 0\n",
        )?;
        fs::write(
            dir.path().join("child.log"),
            "RUN LTP CASE b\nEND LTP CASE b : 0\n",
        )?;
        let available = vec![shard("rv", parent, "rv-batch.log")];
        let plan = vec![shard("rv", parent, "parent.log")];
        let header = ["arch", "selector", "status", "log", "recovery_of"];

        let bad_origin = write_csv(
            dir.path(),
            &header,
            &[
                vec!["rv", parent, "timeout", "parent.log", ""],
                vec![
                    "rv",
                    "ltp-batch:musl:b",
                    "finished",
                    "child.log",
                    "parent.log:0",
                ],
            ],
        )?;
        assert!(select_resume_tasks(&available, &["rv".into()], &bad_origin, &plan, 32).is_err());

        let duplicate_origin = write_csv(
            dir.path(),
            &header,
            &[
                vec!["rv", parent, "timeout", "parent.log", ""],
                vec![
                    "rv",
                    "ltp-batch:musl:b",
                    "finished",
                    "child.log",
                    "parent.log:1",
                ],
                vec![
                    "rv",
                    "ltp-batch:musl:b",
                    "timeout",
                    "child.log",
                    "parent.log:1",
                ],
            ],
        )?;
        assert!(
            select_resume_tasks(&available, &["rv".into()], &duplicate_origin, &plan, 32).is_err()
        );
        Ok(())
    }

    #[test]
    fn external_recovery_origin_with_unstarted_case_is_requeued() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a";
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log", "recovery_of"],
            &[vec![
                "rv",
                selector,
                "not_run_interrupted",
                "",
                "older.log:2",
            ]],
        )?;
        let mut plan = available.clone();
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32).is_err());
        plan[0].recovery_of = "older.log:2".into();
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].selector, selector);
        assert_eq!(tasks[0].recovery_of, "older.log:2");
        Ok(())
    }

    #[test]
    fn zero_exit_missing_markers_keep_distinct_recovery_attempts() -> Result<()> {
        let dir = tempdir()?;
        let source = shard("rv", "ltp-batch:musl:a,a,a", "b.log");
        fs::write(dir.path().join("b.log"), "RUN LTP CASE a\n")?;
        fs::write(dir.path().join("child.log"), "RUN LTP CASE a\n")?;
        fs::write(
            dir.path().join("child2.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 0\n",
        )?;
        let available = vec![source.clone()];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log", "recovery_of"],
            &[
                vec!["rv", &source.selector, "ltp_mismatch", "b.log", ""],
                vec![
                    "rv",
                    "ltp-batch:musl:a",
                    "not_run_interrupted",
                    "",
                    "b.log:1",
                ],
                vec!["rv", "ltp-batch:musl:a", "timeout", "child.log", "b.log:2"],
                vec!["rv", "ltp-batch:musl:a", "finished", "child2.log", ""],
            ],
        )?;
        let plan = vec![
            shard("rv", "ltp-batch:musl:a,a,a", "b.log"),
            shard("rv", "ltp-batch:musl:a", "child2.log"),
        ];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(
            tasks
                .iter()
                .map(|t| t.selector.as_str())
                .collect::<Vec<_>>(),
            ["ltp-batch:musl:a"]
        );
        assert_eq!(tasks[0].recovery_of, "b.log:1");
        Ok(())
    }

    #[test]
    fn long_repeated_cases_share_append_budget_and_keep_occurrences() -> Result<()> {
        let dir = tempdir()?;
        let long = "x".repeat(245);
        let cases = vec![
            long.clone(),
            long.clone(),
            "b".into(),
            "c".into(),
            "b".into(),
            "c".into(),
        ];
        let prefix = "ltp-batch:glibc:";
        let selector = format!("{prefix}{}", cases.join(","));
        let batches = ltp_batches("glibc", &cases, 2)?;
        assert_eq!(
            batches,
            [
                format!("{prefix}{long}"),
                format!("{prefix}{long},b"),
                format!("{prefix}c,b"),
                format!("{prefix}c"),
            ]
        );
        let available: Vec<Shard> = batches
            .iter()
            .enumerate()
            .map(|(i, batch)| shard("la", batch, &format!("la-ltp-glibc-batch-{:04}.log", i + 1)))
            .collect();
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[
                vec!["la", &selector, "not_run_resource_guard", ""],
                vec!["la", &selector, "launch_error", ""],
            ],
        )?;
        let plan = vec![
            shard("la", &selector, "request-0001.log"),
            shard("la", &selector, "request-0002.log"),
        ];
        let tasks = select_resume_tasks(&available, &["la".into()], &csv, &plan, 2)?;
        assert_eq!(
            tasks.iter().map(|t| t.selector.clone()).collect::<Vec<_>>(),
            [batches.clone(), batches].concat()
        );
        let logs: BTreeSet<_> = tasks.iter().map(|t| t.log.clone()).collect();
        assert_eq!(logs.len(), tasks.len());
        assert!(
            logs.iter()
                .all(|log| log.file_name().unwrap().as_encoded_bytes().len() <= 255)
        );
        Ok(())
    }

    #[test]
    fn genuine_active_timeout_marker_does_not_conflict() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a";
        fs::write(
            dir.path().join("batch.log"),
            "RUN LTP CASE a\nTIMEOUT LTP CASE a: deadline observed\n",
        )?;
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[vec!["rv", selector, "timeout", "batch.log"]],
        )?;
        let plan = vec![shard("rv", selector, "batch.log")];
        // The started case is unfinished, not unstarted, so nothing is requeued.
        assert!(select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?.is_empty());
        Ok(())
    }

    #[test]
    fn numeric_duplicate_selector_matches_available_occurrence_by_log_hint() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a";
        let available = vec![
            shard("rv", selector, "rv-batch-0001.log"),
            shard("rv", selector, "rv-batch-0002.log"),
        ];
        fs::write(
            dir.path().join("old-0002.log"),
            "RUN LTP CASE a\nEND LTP CASE a : 0\n",
        )?;
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[
                vec!["rv", selector, "not_run_resource_guard", ""],
                vec!["rv", selector, "finished", "old-0002.log"],
            ],
        )?;
        let plan = vec![
            shard("rv", selector, "old-0001.log"),
            shard("rv", selector, "old-0002.log"),
        ];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].log, PathBuf::from("rv-batch-0001.log"));
        Ok(())
    }

    #[test]
    fn legacy_csv_without_recovery_column_is_history_only() -> Result<()> {
        let dir = tempdir()?;
        let selector = "ltp-batch:musl:a";
        let available = vec![shard("rv", selector, "rv-batch.log")];
        let plan = vec![shard("rv", selector, "old.log")];
        let csv = dir.path().join("results.csv");
        fs::write(
            &csv,
            "arch,selector,status,return_code,duration_s,log\n\
             rv,ltp-batch:musl:a,finished,0,1,old.log\n",
        )?;
        let error = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("history") || error.contains("recovery_of"),
            "{error}"
        );
        Ok(())
    }

    #[test]
    fn missing_plan_rows_are_unknown_instead_of_complete() -> Result<()> {
        let dir = tempdir()?;
        let selector = "musl:plain_testcode.sh";
        let available = vec![shard("rv", selector, "rv-script-0001.log")];
        let plan: Vec<Shard> = (0..100)
            .map(|index| shard("rv", selector, &format!("rv-script-{:04}.log", index + 1)))
            .collect();
        let path = dir.path().join("results.csv");
        let mut text =
            String::from("arch,selector,status,return_code,duration_s,log,recovery_of\n");
        for index in 0..80 {
            text.push_str(&format!(
                "rv,{selector},finished,0,1,rv-script-{:04}.log,\n",
                index + 1
            ));
        }
        fs::write(&path, text)?;
        let error = select_resume_tasks(&available, &["rv".into()], &path, &plan, 32)
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown"), "{error}");
        assert!(error.contains("missing") || error.contains("20"), "{error}");
        Ok(())
    }

    #[test]
    fn resume_preserves_original_plan_order_not_csv_completion_order() -> Result<()> {
        let dir = tempdir()?;
        let selector_a = "musl:a_testcode.sh";
        let selector_b = "musl:b_testcode.sh";
        let available = vec![
            shard("rv", selector_b, "rv-b.log"),
            shard("rv", selector_a, "rv-a.log"),
        ];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[
                vec!["rv", selector_b, "not_run_resource_guard", "plan-b.log"],
                vec!["rv", selector_a, "not_run_resource_guard", "plan-a.log"],
            ],
        )?;
        let plan = vec![
            shard("rv", selector_a, "plan-a.log"),
            shard("rv", selector_b, "plan-b.log"),
        ];
        let tasks = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)?;
        assert_eq!(
            tasks
                .iter()
                .map(|task| (task.selector.as_str(), task.log.to_str().unwrap()))
                .collect::<Vec<_>>(),
            [(selector_a, "rv-a.log"), (selector_b, "rv-b.log")]
        );
        Ok(())
    }

    #[test]
    fn extra_unplanned_record_is_rejected() -> Result<()> {
        let dir = tempdir()?;
        let selector = "musl:plain_testcode.sh";
        let available = vec![shard("rv", selector, "rv-script-0001.log")];
        let plan = vec![shard("rv", selector, "rv-script-0001.log")];
        let csv = write_csv(
            dir.path(),
            &["arch", "selector", "status", "log"],
            &[
                vec!["rv", selector, "finished", "rv-script-0001.log"],
                vec!["rv", selector, "finished", "rv-script-0002.log"],
            ],
        )?;
        let error = select_resume_tasks(&available, &["rv".into()], &csv, &plan, 32)
            .unwrap_err()
            .to_string();
        assert!(error.contains("does not match"), "{error}");
        Ok(())
    }
}
