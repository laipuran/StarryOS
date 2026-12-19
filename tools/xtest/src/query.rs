use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    process::Command,
};

use anyhow::{Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    model::{Attempt, Run},
    store::{HistoricalCell, Store},
};

const MATRIX: [(&str, &str); 4] = [
    ("rv", "musl"),
    ("rv", "glibc"),
    ("la", "musl"),
    ("la", "glibc"),
];

fn git(args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).output()?;
    ensure!(
        output.status.success(),
        "git: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim_end().to_owned())
}

struct Target {
    sha: String,
    tree: String,
    contest: BTreeSet<String>,
}

impl Target {
    fn resolve(rev: &str) -> Result<Self> {
        ensure!(!rev.is_empty(), "缺少目标版本");
        let sha = git(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{rev}^{{commit}}"),
        ])?;
        let tree = git(&["rev-parse", &format!("{sha}^{{tree}}")])?;
        let contest = git(&["cat-file", "blob", &format!("{tree}:runner/contest.txt")])?
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(String::from)
            .collect();
        Ok(Self { sha, tree, contest })
    }
}

fn digest(value: &Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string()))
}

fn known(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| !matches!(s.trim(), "" | "unknown"))
        || value.is_number()
}

fn fingerprint(value: &Value) -> bool {
    let raw = value.as_str().unwrap_or_default();
    let hex = raw.strip_prefix("sha256:").unwrap_or(raw);
    hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

// 全量清单可能有数千项，按运行计算一次序列与环境身份。
struct Context<'a> {
    run: &'a Run,
    cohort: String,
    pairing: String,
    condition: String,
    gaps: BTreeSet<String>,
}

impl<'a> Context<'a> {
    fn new(run: &'a Run) -> Self {
        let m = &run.manifest;
        let mut gaps = BTreeSet::new();
        for (key, reason) in [
            ("image_sha256", "image_unverified"),
            ("runner_sha256", "runner_unverified"),
            ("elf_sha256", "elf_unverified"),
            ("container_id", "container_unverified"),
        ] {
            if !fingerprint(&m[key]) {
                gaps.insert(reason.to_owned());
            }
        }
        let env = &m["environment"];
        if !known(&m["qemu_version"])
            || !["MEM", "SMP", "RUSTUP_TOOLCHAIN"]
                .iter()
                .all(|k| known(&env[*k]))
        {
            gaps.insert("environment_unverified".into());
        }
        if env["SNAPSHOT"] != "y" {
            gaps.insert("snapshot_unverified".into());
        }
        let timeout = if known(&env["FULL_TIMEOUT"]) {
            &env["FULL_TIMEOUT"]
        } else {
            &m["command"][3]
        };
        if !known(timeout) {
            gaps.insert("timeout_unverified".into());
        }
        if let Some(sequences) = m["expected"].as_object() {
            for (libc, sequence) in sequences {
                if !matches!(libc.as_str(), "musl" | "glibc")
                    || !sequence.as_array().is_some_and(|names| {
                        !names.is_empty()
                            && names
                                .iter()
                                .all(|n| n.as_str().is_some_and(|s| !s.is_empty()))
                    })
                {
                    gaps.insert("sequence_unverified".into());
                }
            }
        }
        let mut config = env.clone();
        if let Some(obj) = config.as_object_mut() {
            obj.remove("HOSTFWD_PORT");
        }
        let mut build = m["build_environment"].clone();
        if m["launch_check"] != "passed" || !build.is_object() {
            gaps.insert("build_unverified".into());
        }
        if let Some(selector) = build["TEST_ONLY"].as_str() {
            let valid = match run.mode.as_str() {
                "runner" => m["replay"]["libc"]
                    .as_str()
                    .is_some_and(|libc| selector == format!("replay:{libc}")),
                "full" => selector.is_empty(),
                _ => false,
            };
            if !valid {
                gaps.insert("selector_mismatch".into());
            }
        } else if run.mode == "runner" {
            gaps.insert("selector_unverified".into());
        }
        if let Some(settings) = build.as_object_mut() {
            // TEST_ONLY is embedded in the ELF and compared per selector below.
            settings.remove("TEST_ONLY");
        }
        let common = digest(&json!([
            config,
            timeout,
            m["container_id"],
            build,
            m["build"]
        ]));
        let platform = digest(&json!([
            common,
            m["image_sha256"],
            m["runner_sha256"],
            m["qemu_version"]
        ]));
        // ELF 随源码变化，跨版本对照只核实其存在；同树复测另核对内容。
        let condition = digest(&json!([platform, run.mode, m["expected"]]));
        let replay = if run.mode == "runner" {
            let libc = m["replay"]["libc"].as_str().unwrap_or_default();
            if !matches!(libc, "musl" | "glibc")
                || m["expected"].as_object().map(|v| v.len()) != Some(1)
                || !m["expected"][libc].is_array()
            {
                gaps.insert("sequence_unverified".into());
            }
            &m["expected"][libc]
        } else {
            &Value::Null
        };
        // Replay selectors are compiled per libc. Full runs share one ELF and
        // disk order within an architecture, but not across architectures.
        let cohort = digest(&json!([common, run.mode, replay]));
        let pairing = if run.mode == "full" {
            digest(&json!([condition, m["elf_sha256"]]))
        } else {
            platform
        };
        Self {
            run,
            cohort,
            pairing,
            condition,
            gaps,
        }
    }
}

#[derive(Clone, Copy)]
struct Sample<'a> {
    ctx: &'a Context<'a>,
    a: &'a Attempt,
}

impl Sample<'_> {
    fn matches(self, target: &Target) -> bool {
        self.ctx.run.source_verified && self.ctx.run.tree.as_ref() == Some(&target.tree)
    }

    fn identity_gaps(self) -> BTreeSet<String> {
        let r = self.ctx.run;
        let mut gaps = self.ctx.gaps.clone();
        if !r.source_verified || r.tree.is_none() {
            gaps.insert("source_unverified".into());
        }
        if !matches!(r.mode.as_str(), "runner" | "full") {
            gaps.insert("runner_required".into());
        }
        if !r.errors.is_empty() {
            gaps.insert("run_conflict".into());
        }
        if r.manifest["arch"].as_str() != Some(&self.a.arch) {
            gaps.insert("arch_mismatch".into());
        }
        if self.a.ordinal == 0
            || r.manifest["expected"][&self.a.libc][self.a.ordinal - 1].as_str()
                != Some(&self.a.name)
        {
            gaps.insert("sequence_unverified".into());
        }
        gaps
    }

    fn gaps(self) -> BTreeSet<String> {
        let mut gaps = self.identity_gaps();
        if self.ctx.run.complete != Some(true) {
            gaps.insert("run_incomplete".into());
        }
        if self.a.outcome() != "passing" {
            gaps.insert(self.a.outcome().into());
        }
        if self.a.timeout {
            gaps.insert("timeout".into());
        }
        if self.a.log.is_empty()
            || !matches!((self.a.start,self.a.end),(Some(start),Some(end)) if start>0 && start<end)
        {
            gaps.insert("boundary_unverified".into());
        }
        gaps
    }

    fn evidence(self) -> Value {
        let r = self.ctx.run;
        json!({"run_id":r.id,"revision":r.revision,"source_tree":r.tree,
            "source_verified":r.source_verified,"mode":r.mode,"directory":r.directory,
            "condition":self.ctx.condition,"elf_sha256":r.manifest["elf_sha256"],
            "attempt":self.a,"outcome":self.a.outcome(),"tpass":self.a.count("TPASS"),
            "error_count":r.errors.len(),"first_error":r.errors.first(),"reasons":self.gaps()})
    }
}

type Cells<'a> = [Vec<Sample<'a>>; 4];

fn index<'a>(contexts: &'a [Context<'a>]) -> BTreeMap<&'a str, Cells<'a>> {
    let mut rows = BTreeMap::<&str, Cells>::new();
    for ctx in contexts {
        for a in &ctx.run.attempts {
            if let Some(i) = MATRIX
                .iter()
                .position(|&(arch, libc)| a.arch == arch && a.libc == libc)
            {
                rows.entry(&a.name).or_default()[i].push(Sample { ctx, a });
            }
        }
    }
    for cells in rows.values_mut() {
        for samples in cells {
            samples.sort_by_key(|s| (&s.ctx.run.id, s.a.ordinal));
        }
    }
    rows
}

fn report(kind: &str, rows: Vec<Value>) -> Value {
    json!({"schema_version":1,"rule_version":crate::store::RULES,"query":kind,"cases":rows})
}

pub fn history(runs: &[Run], name: &str) -> Value {
    let contexts: Vec<_> = runs.iter().map(Context::new).collect();
    let cells = index(&contexts).remove(name).unwrap_or_default();
    let matrix: Vec<_> = MATRIX.iter().zip(cells).map(|((arch,libc),samples)| {
        json!({"arch":arch,"libc":libc,"evidence":samples.into_iter().map(Sample::evidence).collect::<Vec<_>>()})
    }).collect();
    report("history", vec![json!({"name":name,"matrix":matrix})])
}

// Pick a compatible set, not the union of all environments ever observed.
// BTreeMap order breaks ties independently of import order and wall time.
fn select_matrix<'a>(cells: &Cells<'a>, target: &Target) -> [Option<Sample<'a>>; 4] {
    type Pair<'a> = [Option<Sample<'a>>; 2];
    let mut groups = BTreeMap::<&str, [BTreeMap<&str, Pair<'a>>; 2]>::new();
    for (i, cell) in cells.iter().enumerate() {
        for &s in cell {
            if !s.matches(target) || !s.gaps().is_empty() {
                continue;
            }
            let by_arch = groups.entry(&s.ctx.cohort).or_default();
            let pair = by_arch[i / 2].entry(&s.ctx.pairing).or_default();
            pair[i % 2].get_or_insert(s);
        }
    }
    groups
        .into_values()
        .map(|arches| {
            let [rv, la] = arches.map(|pairs| {
                pairs
                    .into_values()
                    .max_by_key(|pair| pair.iter().flatten().count())
                    .unwrap_or_default()
            });
            [rv[0], rv[1], la[0], la[1]]
        })
        .max_by_key(|matrix| matrix.iter().flatten().count())
        .unwrap_or_default()
}

type SourceGaps = [BTreeSet<String>; 4];

fn source_gap(verified: bool) -> String {
    if verified {
        "mixed_source"
    } else {
        "source_unverified"
    }
    .into()
}

fn timeout_text(run: &Run) -> Option<String> {
    let environment = &run.manifest["environment"]["FULL_TIMEOUT"];
    let raw = if known(environment) {
        environment
    } else {
        &run.manifest["command"][3]
    };
    match raw {
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => {
            let text = text.trim().trim_end_matches('s');
            (!text.is_empty()).then(|| text.to_owned())
        }
        _ => None,
    }
}

fn retest_command(sample: Option<Sample>, arch: &str, libc: &str, name: &str) -> Vec<Value> {
    let mut command = match sample {
        Some(sample) if sample.ctx.run.mode == "full" => {
            vec![json!("just"), json!("test-full"), json!(arch)]
        }
        Some(sample) => {
            let mut command = vec![
                json!("just"),
                json!("xtest"),
                json!("run"),
                json!(arch),
                json!("--libc"),
                json!(libc),
            ];
            command.extend(
                sample.ctx.run.manifest["expected"][&sample.a.libc]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .cloned(),
            );
            command
        }
        None => vec![
            json!("just"),
            json!("xtest"),
            json!("run"),
            json!(arch),
            json!("--libc"),
            json!(libc),
            json!(name),
        ],
    };
    if let Some(sample) = sample {
        let run = sample.ctx.run;
        let mut environment = BTreeMap::new();
        for (key, default) in [("MEM", "1G"), ("SMP", "1")] {
            if let Some(value) = run.manifest["environment"][key]
                .as_str()
                .filter(|value| *value != default)
            {
                environment.insert(key, value.to_owned());
            }
        }
        if let Some(timeout) = timeout_text(run).filter(|timeout| timeout != "86400") {
            environment.insert("FULL_TIMEOUT", timeout);
        }
        if !environment.is_empty() {
            let mut prefixed = vec![json!("env")];
            prefixed.extend(
                environment
                    .into_iter()
                    .map(|(key, value)| json!(format!("{key}={value}"))),
            );
            prefixed.extend(command);
            command = prefixed;
        }
    }
    command
}

fn assess(name: &str, cells: &Cells, target: &Target, history: SourceGaps) -> Value {
    let included = target.contest.contains(name);
    let mut matrix = Vec::new();
    let mut retest = Vec::new();
    let mut reasons = BTreeSet::new();
    if included {
        reasons.insert("included".to_owned());
    }
    let selected = select_matrix(cells, target);
    let reference = selected.iter().flatten().next().copied();
    for (((&(arch, libc), samples), choice), mut gaps) in
        MATRIX.iter().zip(cells).zip(selected).zip(history)
    {
        let mut outcomes = BTreeSet::new();
        let mut stale = Vec::new();
        let mut flaky = false;
        let mut run_conflict = false;
        let mut eligible = false;
        let mut evidence = Vec::new();
        for &s in samples {
            let r = s.ctx.run;
            if r.tree.as_ref() != Some(&target.tree) {
                gaps.insert(source_gap(r.source_verified));
                stale.push(s.evidence());
                continue;
            }
            evidence.push(s.evidence());
            // A legacy clean tree locates historical observations but lacks
            // the build-time checks required for admission or comparisons.
            if !r.source_verified {
                gaps.extend(s.gaps());
                continue;
            }
            let outcome = s.a.outcome();
            if matches!(r.mode.as_str(), "runner" | "full") {
                outcomes.insert(outcome);
            }
            let issues = s.gaps();
            eligible |= issues.is_empty();
            gaps.extend(issues);
            if let Some(selected) = choice
                && selected.ctx.condition == s.ctx.condition
                && selected.ctx.run.manifest["elf_sha256"] == r.manifest["elf_sha256"]
            {
                // Selection already requires one strict pass under these conditions.
                flaky |= !matches!(outcome, "passing" | "not_run");
                // Missing historical copies do not contradict an intact original.
                run_conflict |= r
                    .errors
                    .iter()
                    .any(|error| error.contains("conflict") || error.contains("digest mismatch"));
            }
        }
        if eligible {
            gaps.clear();
            if choice.is_none() {
                gaps.insert("environment_mismatch".into());
            }
        }
        if flaky {
            gaps.insert("flaky".into());
        }
        if run_conflict {
            gaps.insert("run_conflict".into());
        }
        if evidence.is_empty() {
            gaps.insert(format!("missing_{arch}_{libc}"));
        }
        if !gaps.is_empty() {
            reasons.extend(gaps.iter().cloned());
            let command = retest_command(reference, arch, libc, name);
            retest.push(json!({"arch":arch,"libc":libc,"command":command}));
        }
        let observed = if flaky {
            "Inconclusive"
        } else if outcomes.contains("passing") {
            "Passing"
        } else if outcomes.contains("failed") || outcomes.contains("timeout") {
            "Failed"
        } else if outcomes.contains("incomplete") {
            "Incomplete"
        } else if outcomes.contains("skipped") || outcomes.contains("partial_skip") {
            "Skipped"
        } else if outcomes.iter().all(|o| *o == "not_run") {
            "Unknown"
        } else {
            "Inconclusive"
        };
        matrix.push(
            json!({"arch":arch,"libc":libc,"observed":observed,"flaky":flaky,
            "selected":choice.map(|s|json!({"run_id":s.ctx.run.id,"ordinal":s.a.ordinal,"log":s.a.log,"line":s.a.start})),
            "reasons":gaps,"evidence":evidence,"stale":stale}),
        );
    }
    json!({"name":name,"included":included,"stage":if reasons.is_empty() {"Candidate"} else {"Blocked"},
        "matrix":matrix,"reasons":reasons,"retest":retest})
}

pub fn selected(runs: &[Run], rev: &str, names: &[String]) -> Result<Vec<Value>> {
    let target = Target::resolve(rev)?;
    let contexts: Vec<_> = runs.iter().map(Context::new).collect();
    let rows = index(&contexts);
    let empty = Cells::default();
    Ok(names
        .iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|name| {
            assess(
                name,
                rows.get(name.as_str()).unwrap_or(&empty),
                &target,
                SourceGaps::default(),
            )
        })
        .collect())
}

#[derive(Clone, Copy, PartialEq)]
pub enum Listing {
    Status,
    Candidates,
    Explain,
}

pub async fn status(db: &mut Store, rev: &str, listing: Listing, json: bool) -> Result<Value> {
    let target = Target::resolve(rev)?;
    let (runs, historical) = match (listing, json) {
        (Listing::Candidates, true) => (db.candidates(&target.tree).await?, vec![]),
        // Every admitted cell has an eligible observation, so stale gaps
        // are cleared and only target-tree evidence is rendered.
        (Listing::Candidates, false) => (db.for_tree(&target.tree).await?, vec![]),
        // JSON keeps off-tree history as stale evidence; only target-tree
        // runs need original-file review for admission.
        (_, true) => (db.read_scoped(&target.tree).await?, vec![]),
        (_, false) => db.brief(&target.tree).await?,
    };
    let mut output = status_rows(&runs, rev, &target, listing != Listing::Status, historical);
    if listing == Listing::Candidates
        && let Some(cases) = output["cases"].as_array_mut()
    {
        cases.retain(|c| c["stage"] == "Candidate");
    }
    Ok(output)
}

fn status_rows(
    runs: &[Run],
    rev: &str,
    target: &Target,
    candidates_only: bool,
    historical: Vec<HistoricalCell>,
) -> Value {
    let contexts: Vec<_> = runs.iter().map(Context::new).collect();
    let mut rows = index(&contexts);
    let mut gaps = BTreeMap::<&str, SourceGaps>::new();
    for cell in &historical {
        if let Some(i) = MATRIX
            .iter()
            .position(|&(arch, libc)| arch == cell.arch && libc == cell.libc)
        {
            rows.entry(&cell.name).or_default();
            gaps.entry(&cell.name).or_default()[i].insert(source_gap(cell.verified));
        }
    }
    if !candidates_only {
        for name in &target.contest {
            rows.entry(name).or_default();
        }
    }
    let cases = rows
        .into_iter()
        .filter(|(name, _)| !candidates_only || !target.contest.contains(*name))
        .map(|(name, cells)| assess(name, &cells, target, gaps.remove(name).unwrap_or_default()))
        .collect();
    let mut output = report(
        if candidates_only {
            "candidates"
        } else {
            "status"
        },
        cases,
    );
    output["rev"] = json!(rev);
    output["target_sha"] = json!(target.sha);
    output["target_tree"] = json!(target.tree);
    output
}

fn compare(samples: &[Sample], base: &Target, target: &Target) -> Value {
    let mut changes = BTreeSet::new();
    let mut groups = BTreeMap::<_, [Vec<Sample>; 2]>::new();
    let mut evidence = [Vec::new(), Vec::new()];
    for &s in samples {
        for (i, rev) in [base, target].into_iter().enumerate() {
            if !s.matches(rev) {
                continue;
            }
            evidence[i].push(s.evidence());
            if s.identity_gaps().is_empty() && s.a.errors.is_empty() {
                groups.entry((&s.ctx.condition, s.a.ordinal)).or_default()[i].push(s);
            } else {
                changes.insert("incomparable");
            }
        }
    }
    if evidence[0].is_empty() || evidence[1].is_empty() {
        changes.insert("untested");
    }
    for [before, after] in groups.values() {
        if before.is_empty() || after.is_empty() {
            if !changes.contains("untested") {
                changes.insert("incomparable");
            }
            continue;
        }
        let outcomes =
            |list: &[Sample]| list.iter().map(|s| s.a.outcome()).collect::<BTreeSet<_>>();
        let (a, b) = (outcomes(before), outcomes(after));
        if a.len() > 1 || b.len() > 1 {
            changes.insert(
                if (a.len() > 1 && a.contains("passing")) || (b.len() > 1 && b.contains("passing"))
                {
                    "flaky"
                } else {
                    "inconclusive"
                },
            );
            continue;
        }
        let (old, new) = (*a.first().unwrap(), *b.first().unwrap());
        let covered = |o| !matches!(o, "not_run" | "incomplete");
        if !covered(old) && covered(new) {
            changes.insert("coverage_added");
        }
        if covered(old) && !covered(new) {
            changes.insert("coverage_lost");
        }
        if old == "passing" && matches!(new, "failed" | "timeout") {
            changes.insert("regressed");
        }
        if covered(old) && covered(new) {
            let counts = |list: &[Sample]| {
                list.iter()
                    .map(|s| s.a.count("TPASS"))
                    .collect::<BTreeSet<_>>()
            };
            let (x, y) = (counts(before), counts(after));
            if y.first() < x.first() {
                changes.insert("assertions_reduced");
            }
            if y.last() > x.last() {
                changes.insert("assertions_increased");
            }
        }
        if old != new {
            changes.insert("outcome_changed");
        }
    }
    let [from, to] = evidence;
    json!({"changes":changes,"base":from,"target":to})
}

fn interval(samples: &[Sample], base: &Target, path: &[Target], cell: &mut Value) {
    let trees: BTreeSet<_> = samples
        .iter()
        .filter(|s| s.ctx.run.source_verified && s.a.start.is_some())
        .filter_map(|s| s.ctx.run.tree.as_ref())
        .collect();
    let mut missing = Vec::new();
    let mut start = None;
    for (i, rev) in path.iter().enumerate() {
        if !trees.contains(&rev.tree) && i + 1 < path.len() {
            start.get_or_insert(i);
            continue;
        }
        if let Some(first) = start.take() {
            missing.push(json!({"from":path[first].sha,"through":path[i-1].sha,"count":i-first}));
        }
        if cell["first_change"].is_null() && trees.contains(&base.tree) && rev.tree != base.tree {
            let result = if i + 1 == path.len() {
                None
            } else {
                Some(compare(samples, base, rev))
            };
            let comparison = result.as_ref().unwrap_or(cell);
            if comparison["changes"].as_array().is_some_and(|changes| {
                changes.iter().any(|c| {
                    matches!(
                        c.as_str(),
                        Some("outcome_changed" | "assertions_reduced" | "assertions_increased")
                    )
                })
            }) {
                cell["first_change"] = json!({"sha":rev.sha,"changes":comparison["changes"],"evidence":comparison["target"]});
            }
        }
    }
    cell["untested_intervals"] = json!(missing);
}

pub async fn diff(db: &mut Store, base: &str, target: &str) -> Result<Value> {
    let base = Target::resolve(base)?;
    let target = Target::resolve(target)?;
    let log = git(&[
        "log",
        "--ancestry-path",
        "--topo-order",
        "--reverse",
        "--format=%H %T",
        &format!("{}..{}", base.sha, target.sha),
    ])?;
    let path: Vec<_> = log
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(sha, tree)| Target {
            sha: sha.into(),
            tree: tree.into(),
            contest: BTreeSet::new(),
        })
        .collect();
    let mut trees = vec![base.tree.as_str(), target.tree.as_str()];
    trees.extend(path.iter().map(|rev| rev.tree.as_str()));
    let runs = db.for_trees(&trees).await?;
    let contexts: Vec<_> = runs.iter().map(Context::new).collect();
    let mut cases = Vec::new();
    for (name, cells) in index(&contexts) {
        if !cells
            .iter()
            .flatten()
            .any(|s| s.matches(&base) || s.matches(&target))
        {
            continue;
        }
        let matrix: Vec<_> = MATRIX
            .iter()
            .zip(cells)
            .map(|((arch, libc), samples)| {
                let mut cell = compare(&samples, &base, &target);
                interval(&samples, &base, &path, &mut cell);
                cell["arch"] = json!(arch);
                cell["libc"] = json!(libc);
                cell
            })
            .collect();
        cases.push(
            json!({"name":name,"matrix":matrix,"base_included":base.contest.contains(name),
            "included":target.contest.contains(name)}),
        );
    }
    let mut output = report("diff", cases);
    output["base_sha"] = json!(base.sha);
    output["base_tree"] = json!(base.tree);
    output["target_sha"] = json!(target.sha);
    output["target_tree"] = json!(target.tree);
    output["comparison"] = json!(if path.is_empty() {
        "endpoints_only"
    } else {
        "ancestry_topological"
    });
    Ok(output)
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("-")
}

pub fn render(value: &Value) -> String {
    let mut out = format!(
        "{} · rule {}\n",
        text(&value["query"]),
        value["rule_version"]
    );
    if value["base_sha"].is_string() {
        let _ = writeln!(
            out,
            "基线 {} · {}",
            text(&value["base_sha"]),
            text(&value["comparison"])
        );
    }
    if value["target_sha"].is_string() {
        let _ = writeln!(
            out,
            "目标 {} · tree {}",
            text(&value["target_sha"]),
            text(&value["target_tree"])
        );
    }
    for row in value["cases"].as_array().into_iter().flatten() {
        out.push_str(text(&row["name"]));
        if let Some(included) = row["included"].as_bool() {
            out.push_str(if included { " Included" } else { " Excluded" });
        }
        if row["stage"].is_string() {
            let _ = write!(out, " {}", text(&row["stage"]));
        }
        out.push('\n');
        for cell in row["matrix"].as_array().into_iter().flatten() {
            let _ = write!(out, "  {}/{}", text(&cell["arch"]), text(&cell["libc"]));
            if cell["observed"].is_string() {
                let _ = write!(out, " {}", text(&cell["observed"]));
            }
            if let Some(id) = cell["selected"]["run_id"].as_str() {
                let _ = write!(out, " selected={id}:{}", cell["selected"]["ordinal"]);
            }
            for key in ["reasons", "changes"] {
                for reason in cell[key].as_array().into_iter().flatten() {
                    let _ = write!(out, " {}", text(reason));
                }
            }
            if let Some(sha) = cell["first_change"]["sha"].as_str() {
                let _ = write!(out, " 首次观测变化 {sha}");
            }
            for gap in cell["untested_intervals"].as_array().into_iter().flatten() {
                let _ = write!(
                    out,
                    " 未测 {}..{}",
                    text(&gap["from"]),
                    text(&gap["through"])
                );
            }
            for key in ["evidence", "base", "target"] {
                for e in cell[key].as_array().into_iter().flatten() {
                    let a = &e["attempt"];
                    let _ = write!(
                        out,
                        "\n    {key} {} {} {} {} TPASS={} {}/{}:{}",
                        text(&e["run_id"]),
                        text(&e["revision"]),
                        text(&e["mode"]),
                        text(&e["outcome"]),
                        e["tpass"],
                        text(&e["directory"]),
                        text(&a["log"]),
                        a["start"]
                    );
                    if !e["reasons"].as_array().is_none_or(Vec::is_empty) {
                        let _ = write!(out, " {}", e["reasons"]);
                    }
                }
            }
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASE: &str = "Xtest_64.sh";

    fn run(tree: &str, arch: &str, libc: &str) -> Run {
        let platform = if arch == "rv" { "a" } else { "b" }.repeat(64);
        let attempt = Attempt {
            arch: arch.into(),
            libc: libc.into(),
            name: CASE.into(),
            ordinal: 1,
            start: Some(1),
            end: Some(4),
            log: format!("{arch}.log"),
            exit: Some(0),
            cleaned: Some(true),
            assertions: BTreeMap::from([("TPASS".into(), vec![2, 3])]),
            ..Default::default()
        };
        Run {
            id: format!("{arch}-{libc}"),
            mode: "runner".into(),
            tree: Some(tree.into()),
            revision: Some("f".repeat(40)),
            source_verified: true,
            complete: Some(true),
            attempts: vec![attempt],
            manifest: json!({"arch":arch,"expected":{(libc):[CASE]},
                "launch_check":"passed","build_environment":{"TEST_ONLY":format!("replay:{libc}")},
                "replay":{"libc":libc},
                "image_sha256":platform,"elf_sha256":platform,"runner_sha256":platform,
                "container_id":format!("sha256:{}","c".repeat(64)),"qemu_version":"9",
                "environment":{"MEM":"1G","SMP":"1","SNAPSHOT":"y","RUSTUP_TOOLCHAIN":"stable"},
                "command":["timeout","-k","20s","86400s"]}),
            ..Default::default()
        }
    }

    fn matrix(tree: &str) -> Vec<Run> {
        MATRIX.map(|(arch, libc)| run(tree, arch, libc)).into()
    }

    #[test]
    fn choose_compatible_matrix_without_pooling_unrelated_runs() {
        let target = Target {
            sha: "a".into(),
            tree: "t".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = matrix("t");
        let mut extra = runs[0].clone();
        extra.id = "other".into();
        extra.manifest["environment"]["SMP"] = "4".into();
        runs.push(extra);
        let mut unavailable = runs[1].clone();
        unavailable.id = "lost".into();
        unavailable.errors.push("missing original".into());
        runs.push(unavailable);
        let result = row(&runs, &target);
        assert_eq!(result["stage"], "Candidate");
        assert_eq!(result["matrix"][0]["selected"]["run_id"], "rv-musl");
        assert_eq!(result["matrix"][1]["selected"]["run_id"], "rv-glibc");
        runs.reverse();
        assert_eq!(result, row(&runs, &target));
        let mut ordered = matrix("t");
        for run in &mut ordered[..3] {
            let a = &mut run.attempts[0];
            a.ordinal = 2;
            run.manifest["expected"][&a.libc] = json!(["prefix", CASE]);
        }
        let ordered = row(&ordered, &target);
        assert_eq!(
            ordered["retest"][0]["command"],
            json!([
                "just", "xtest", "run", "la", "--libc", "glibc", "prefix", CASE
            ])
        );
        for (mode, names) in [("runner", json!(["prefix", CASE])), ("full", json!([CASE]))] {
            let mut runs = matrix("t");
            runs[3].mode = mode.into();
            runs[3].manifest["expected"]["glibc"] = names;
            if mode == "full" {
                runs[3].manifest["build_environment"]["TEST_ONLY"] = "".into();
                runs[3].manifest["expected"]["musl"] = json!([CASE]);
            } else {
                runs[3].attempts[0].ordinal = 2;
            }
            let result = row(&runs, &target);
            assert_eq!(result["stage"], "Blocked");
            assert_eq!(result["retest"].as_array().unwrap().len(), 1);
            assert_eq!(
                result["matrix"][3]["reasons"],
                json!(["environment_mismatch"])
            );
        }
    }

    #[test]
    fn replay_elf_is_bound_to_its_compiled_selector() {
        let target = Target {
            sha: "a".into(),
            tree: "t".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = matrix("t");
        runs[1].manifest["elf_sha256"] = json!("d".repeat(64));
        assert_eq!(row(&runs, &target)["stage"], "Candidate");
        runs[1].manifest["build_environment"]["TEST_ONLY"] = json!("replay:musl");
        assert_eq!(row(&runs, &target)["stage"], "Blocked");
        runs[0].source_verified = false;
        let v = row(&runs, &target);
        assert_eq!(v["matrix"][0]["observed"], "Unknown");
        assert_eq!(v["matrix"][0]["evidence"][0]["tpass"], 2);
    }

    #[test]
    fn same_tree_across_commits_and_exact_history() {
        let target = Target::resolve("HEAD").unwrap();
        let runs = matrix(&target.tree);
        let v = status_rows(&runs, "HEAD", &target, true, vec![]);
        assert_eq!(v["target_sha"], target.sha);
        assert_eq!(v["cases"][0]["stage"], "Candidate");
        assert_eq!(
            v["cases"][0]["matrix"][3]["evidence"][0]["revision"],
            "f".repeat(40)
        );
        assert!(render(&v).contains("la/glibc Passing"));
        assert!(render(&history(&runs, CASE)).contains("rv.log:1"));
        assert!(!render(&history(&runs, "xtest_64.sh")).contains("rv.log"));
        assert!(Target::resolve("--help").is_err());
    }

    fn row(runs: &[Run], target: &Target) -> Value {
        let contexts: Vec<_> = runs.iter().map(Context::new).collect();
        assess(CASE, &index(&contexts)[CASE], target, SourceGaps::default())
    }

    #[test]
    fn membership_and_retest_are_independent() {
        let mut target = Target {
            sha: "base".into(),
            tree: "first".into(),
            contest: BTreeSet::from([CASE.into()]),
        };
        let mut runs = matrix("first");
        let included = row(&runs, &target);
        assert_eq!(included["stage"], "Blocked");
        assert_eq!(included["retest"], json!([]));
        target.contest.clear();
        for r in &mut runs[2..] {
            r.tree = Some("second".into());
        }
        let v = row(&runs, &target);
        assert_eq!(v["retest"].as_array().unwrap().len(), 2);
        assert_eq!(v["retest"][0]["arch"], "la");
        assert_eq!(v["matrix"][3]["observed"], "Unknown");
        target.tree = "second".into();
        assert_eq!(row(&runs, &target)["retest"][0]["arch"], "rv");
    }

    #[test]
    fn historical_success_does_not_override_gaps_or_failure() {
        let target = Target {
            sha: "a".into(),
            tree: "t".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = matrix("t");
        runs[0].manifest["image_sha256"] = Value::Null;
        runs[1].mode = "shards".into();
        runs[2].errors.push("missing original".into());
        runs[3].source_verified = false;
        let v = row(&runs, &target);
        assert_eq!(v["retest"].as_array().unwrap().len(), 4);
        assert_eq!(v["matrix"][0]["observed"], "Passing");
        assert_eq!(v["matrix"][0]["reasons"], json!(["image_unverified"]));
        let mut runs = matrix("t");
        let mut failed = runs[0].clone();
        failed.id = "retry".into();
        failed.attempts[0].timeout = true;
        runs.push(failed);
        let v = row(&runs, &target);
        assert_eq!(v["matrix"][0]["flaky"], true);
        assert_eq!(v["stage"], "Blocked");
        runs.pop();
        runs[0].manifest["image_sha256"] = json!("d".repeat(64));
        assert_eq!(row(&runs, &target)["stage"], "Blocked");
    }

    #[test]
    fn first_observation_does_not_blame_untested_commits() {
        let rev = |id: &str| Target {
            sha: id.into(),
            tree: id.into(),
            contest: BTreeSet::new(),
        };
        let base = rev("base");
        let path = [rev("gap"), rev("changed"), rev("target")];
        let mut runs = [
            run("base", "rv", "musl"),
            run("changed", "rv", "musl"),
            run("target", "rv", "musl"),
        ];
        runs[1].attempts[0].exit = Some(1);
        let contexts: Vec<_> = runs.iter().map(Context::new).collect();
        let rows = index(&contexts);
        let samples = &rows[CASE][0];
        let mut cell = compare(samples, &base, &path[2]);
        interval(samples, &base, &path, &mut cell);
        assert_eq!(cell["changes"], json!([]));
        assert_eq!(cell["first_change"]["sha"], "changed");
        assert_eq!(
            cell["untested_intervals"],
            json!([{"from":"gap","through":"gap","count":1}])
        );
    }

    #[test]
    fn comparable_pair_distinguishes_loss_regression_and_assertions() {
        let base = Target {
            sha: "a".into(),
            tree: "old".into(),
            contest: BTreeSet::new(),
        };
        let target = Target {
            sha: "b".into(),
            tree: "new".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = vec![run("old", "rv", "musl"), run("new", "rv", "musl")];
        let changes = |runs: &[Run]| {
            let contexts: Vec<_> = runs.iter().map(Context::new).collect();
            compare(&index(&contexts)[CASE][0], &base, &target)["changes"].clone()
        };
        assert_eq!(changes(&runs[..1]), json!(["untested"]));
        runs[1].attempts[0]
            .assertions
            .get_mut("TPASS")
            .unwrap()
            .pop();
        assert_eq!(changes(&runs), json!(["assertions_reduced"]));
        runs[1].attempts[0].exit = Some(1);
        assert!(
            changes(&runs)
                .as_array()
                .unwrap()
                .contains(&json!("regressed"))
        );
        runs[1].attempts[0].exit = None;
        assert_eq!(changes(&runs), json!(["coverage_lost", "outcome_changed"]));
        runs[1].manifest["expected"]["musl"] = json!(["prefix", CASE]);
        assert_eq!(changes(&runs), json!(["incomparable"]));
    }

    #[test]
    fn selected_condition_separates_flaky_from_other_environment_and_sequence() {
        let target = Target {
            sha: "a".into(),
            tree: "t".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = matrix("t");
        let mut sequence_failure = runs[0].clone();
        sequence_failure.id = "sequence-failure".into();
        sequence_failure.manifest["expected"]["musl"] = json!(["before", CASE]);
        sequence_failure.attempts[0].ordinal = 2;
        sequence_failure.attempts[0].exit = Some(1);
        runs.push(sequence_failure);
        let v = row(&runs, &target);
        assert_eq!(v["stage"], "Candidate");
        assert_eq!(v["reasons"], json!([]));
        assert_eq!(v["matrix"][0]["flaky"], false);
        assert_eq!(v["matrix"][0]["selected"]["run_id"], "rv-musl");
        assert_eq!(v["retest"], json!([]));

        let mut smp2_pass = runs[0].clone();
        smp2_pass.id = "smp2-pass".into();
        smp2_pass.manifest["environment"]["SMP"] = json!("2");
        let mut smp2_fail = smp2_pass.clone();
        smp2_fail.id = "smp2-fail".into();
        smp2_fail.attempts[0].exit = Some(1);
        runs.extend([smp2_pass, smp2_fail]);
        let v = row(&runs, &target);
        assert_eq!(v["stage"], "Candidate");
        assert_eq!(v["reasons"], json!([]));
        assert_eq!(v["matrix"][0]["flaky"], false);
        assert_eq!(v["matrix"][0]["selected"]["run_id"], "rv-musl");
        assert_eq!(v["retest"], json!([]));
        let evidence = v["matrix"][0]["evidence"].as_array().unwrap();
        assert!(evidence.iter().any(|e| {
            e["run_id"] == "smp2-fail"
                && e["reasons"].as_array().unwrap().contains(&json!("failed"))
        }));
        let mut conflict = runs[0].clone();
        conflict.id = "changed-original".into();
        conflict.errors.push("conflicting_run_id".into());
        runs.push(conflict);
        assert_eq!(row(&runs, &target)["reasons"], json!(["run_conflict"]));
    }

    #[test]
    fn selected_condition_flaky_retest_carries_selected_environment_and_mode() {
        let target = Target {
            sha: "a".into(),
            tree: "t".into(),
            contest: BTreeSet::new(),
        };
        let mut runs = matrix("t");
        for r in &mut runs {
            r.manifest["environment"]["SMP"] = json!("2");
        }
        let mut failed = runs[0].clone();
        failed.id = "smp2-retry".into();
        failed.attempts[0].exit = Some(1);
        runs.push(failed);
        let v = row(&runs, &target);
        assert_eq!(v["stage"], "Blocked");
        assert_eq!(v["matrix"][0]["flaky"], true);
        assert_eq!(v["matrix"][0]["reasons"], json!(["flaky"]));
        assert_eq!(
            v["retest"][0]["command"],
            json!([
                "env", "SMP=2", "just", "xtest", "run", "rv", "--libc", "musl", CASE
            ])
        );

        let mut full = matrix("t");
        for r in &mut full {
            r.mode = "full".into();
            r.manifest["build_environment"]["TEST_ONLY"] = json!("");
            r.manifest["expected"] = json!({"musl":[CASE],"glibc":[CASE]});
            r.manifest["environment"]["SMP"] = json!("2");
            r.manifest["environment"]["MEM"] = json!("2G");
            r.manifest["command"][3] = json!("30s");
        }
        let mut retry = full[0].clone();
        retry.id = "full-retry".into();
        retry.attempts[0].exit = Some(1);
        full.push(retry);
        let v = row(&full, &target);
        assert_eq!(v["stage"], "Blocked");
        assert_eq!(v["matrix"][0]["flaky"], true);
        assert_eq!(
            v["retest"][0]["command"],
            json!([
                "env",
                "FULL_TIMEOUT=30",
                "MEM=2G",
                "SMP=2",
                "just",
                "test-full",
                "rv"
            ])
        );
    }
}
