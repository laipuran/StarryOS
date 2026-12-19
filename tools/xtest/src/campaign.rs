use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{import, model::Attempt};

type Cases = BTreeMap<String, Vec<String>>;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Invocation {
    pub arch: String,
    pub image_sha256: String,
    pub container_id: String,
    pub resources: BTreeMap<String, String>,
    pub planned_expected: Cases,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExecutionPlan {
    pub version: u32,
    pub mode: String,
    pub revision: String,
    pub source_tree: String,
    pub source_digest: String,
    pub included: Vec<String>,
    pub patches: Vec<String>,
    pub snapshot: bool,
    pub invocations: Vec<Invocation>,
}

impl ExecutionPlan {
    pub(crate) fn prepared(mode: &str, source: [u8; 32], inputs: &[Value]) -> Result<Self> {
        let first = inputs.first().context("empty campaign")?;
        let mut invocations = Vec::new();
        for record in inputs {
            for key in ["revision", "source_tree", "included", "patches"] {
                ensure!(record[key] == first[key], "different prepared {key}");
            }
            invocations.push(serde_json::from_value(record.clone())?);
        }
        let plan = Self {
            version: 1,
            mode: mode.into(),
            revision: serde_json::from_value(first["revision"].clone())?,
            source_tree: serde_json::from_value(first["source_tree"].clone())?,
            source_digest: format!("{:x}", sha2::digest::Output::<Sha256>::from(source)),
            included: serde_json::from_value(first["included"].clone())?,
            patches: first["patches"]
                .as_array()
                .context("missing patches")?
                .iter()
                .map(|p| Ok(p["sha256"].as_str().context("missing patch digest")?.into()))
                .collect::<Result<_>>()?,
            snapshot: true,
            invocations,
        };
        plan.validate()?;
        Ok(plan)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1 && self.snapshot && !self.invocations.is_empty(),
            "invalid plan"
        );
        let mut seen = BTreeSet::new();
        for vm in &self.invocations {
            ensure!(
                matches!(vm.arch.as_str(), "rv" | "la"),
                "invalid architecture"
            );
            ensure!(
                match self.mode.as_str() {
                    "runner" => vm.planned_expected.len() == 1,
                    "full" => vm.planned_expected.len() == 2,
                    _ => false,
                },
                "invalid execution mode or libc selection"
            );
            for (libc, names) in &vm.planned_expected {
                ensure!(
                    matches!(libc.as_str(), "musl" | "glibc")
                        && seen.insert((&vm.arch, libc))
                        && !names.is_empty()
                        && !names.iter().any(String::is_empty),
                    "invalid or repeated plan group"
                );
            }
        }
        Ok(())
    }

    pub fn id(&self) -> Result<String> {
        self.validate()?;
        Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(self)?)))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Campaign {
    pub id: String,
    pub plan_id: String,
    pub plan: ExecutionPlan,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Assignment {
    pub campaign_id: String,
    pub plan_id: String,
    pub number: usize,
    pub run_id: String,
    pub resume_from: Option<String>,
    pub invocation: usize,
    pub ordinals: BTreeMap<String, Vec<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttemptDirectory {
    pub number: usize,
    pub run_id: String,
    pub path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct Observation {
    pub run_id: String,
    pub evidence: Attempt,
}

#[derive(Debug, Serialize)]
pub struct Position {
    pub arch: String,
    pub libc: String,
    pub ordinal: usize,
    pub name: String,
    pub first: Option<Observation>,
    pub later: Vec<Observation>,
}

#[derive(Debug, Serialize)]
pub struct Coverage {
    pub campaign_id: String,
    pub plan_id: String,
    pub assignments: Vec<Assignment>,
    pub positions: Vec<Position>,
    pub started: usize,
    pub statuses: usize,
    pub conflicts: Vec<String>,
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    Ok(serde_json::from_slice(
        &fs::read(path).with_context(|| path.display().to_string())?,
    )?)
}

pub(crate) fn publish(path: &Path, value: &impl Serialize) -> Result<()> {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("{}.{seq}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        let mut file = File::create_new(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(value)?)?;
        file.sync_all()?;
        fs::hard_link(&tmp, path)?;
        Ok(())
    })();
    let _ = fs::remove_file(&tmp);
    result?;
    File::open(path.parent().unwrap())?.sync_all()?;
    Ok(())
}

impl Campaign {
    pub fn create(dir: &Path, id: String, plan: ExecutionPlan) -> Result<Self> {
        ensure!(!id.is_empty(), "empty campaign id");
        let campaign = Self {
            id,
            plan_id: plan.id()?,
            plan,
        };
        fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
        fs::create_dir(dir.join("attempts")).with_context(|| dir.display().to_string())?;
        publish(&dir.join("campaign.json"), &campaign)?;
        Ok(campaign)
    }

    pub fn open(dir: &Path) -> Result<Self> {
        let campaign: Self = read(&dir.join("campaign.json"))?;
        ensure!(!campaign.id.is_empty(), "empty campaign id");
        ensure!(
            campaign.plan.id()? == campaign.plan_id,
            "campaign plan digest mismatch"
        );
        Ok(campaign)
    }

    fn expected_positions(&self, a: &Assignment) -> Result<Cases> {
        ensure!(
            a.campaign_id == self.id && a.plan_id == self.plan_id && a.number > 0,
            "invalid campaign association"
        );
        let vm = self
            .plan
            .invocations
            .get(a.invocation)
            .context("invalid invocation")?;
        let mut expected = Cases::new();
        for (libc, ordinals) in &a.ordinals {
            let names = vm.planned_expected.get(libc).context("unplanned libc")?;
            ensure!(
                !ordinals.is_empty()
                    && ordinals.iter().all(|&i| (1..=names.len()).contains(&i))
                    && ordinals.windows(2).all(|w| w[0] < w[1]),
                "invalid request order"
            );
            let cases = ordinals
                .iter()
                .map(|&i| names[i - 1].clone())
                .collect::<Vec<_>>();
            expected.insert(libc.clone(), cases);
        }
        ensure!(
            !expected.is_empty() && (self.plan.mode != "full" || expected == vm.planned_expected),
            "cannot filter a full invocation"
        );
        Ok(expected)
    }

    fn expected(&self, a: &Assignment) -> Result<Cases> {
        ensure!(
            !a.run_id.is_empty()
                && a.run_id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            "invalid campaign association"
        );
        self.expected_positions(a)
    }

    pub(crate) fn validate_assignment(&self, a: &Assignment) -> Result<()> {
        self.expected(a).map(|_| ())
    }

    pub(crate) fn register(&self, dir: &Path, a: &Assignment, mut inputs: Value) -> Result<()> {
        let expected = self.expected(a)?;
        ensure!(inputs.is_object(), "invalid prepared inputs");
        ensure!(inputs["run_id"] == a.run_id, "run ID mismatch");
        if self.plan.mode == "runner" {
            ensure!(inputs["replay"].is_object(), "missing replay input");
            let cases = expected.values().next().context("empty runner expected")?;
            inputs["replay"]["cases"] = json!(cases);
        }
        inputs["planned_expected"] = json!(expected);
        inputs["campaign_attempt"] = json!(a);
        inputs["resume_from"] = json!(a.resume_from);
        inputs["attempt"] = json!(a.number);
        let run = dir.join(&a.run_id);
        ensure!(run.is_dir(), "missing prepared run directory");
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = run.join(format!(".inputs.{}.{seq}.tmp", std::process::id()));
        let write = (|| -> Result<()> {
            fs::write(&tmp, serde_json::to_vec_pretty(&inputs)?)?;
            fs::rename(&tmp, run.join("inputs.json"))?;
            Ok(())
        })();
        let _ = fs::remove_file(&tmp);
        write?;
        publish(&dir.join(format!("attempts/{}.json", a.number)), a)
    }

    fn assignments(&self, dir: &Path) -> Result<Vec<Assignment>> {
        let mut records = BTreeMap::new();
        for entry in fs::read_dir(dir.join("attempts"))
            .with_context(|| dir.join("attempts").display().to_string())?
        {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                let a: Assignment = read(&path)?;
                ensure!(
                    records.insert(a.number, a).is_none(),
                    "duplicate assignment"
                );
            }
        }
        let mut seen = BTreeMap::new();
        let mut assignments = Vec::new();
        for a in records.into_values() {
            self.expected(&a)?;
            ensure!(
                a.number == assignments.len() + 1
                    && a.resume_from
                        .as_ref()
                        .is_none_or(|id| seen.get(id) == Some(&a.invocation))
                    && seen.insert(a.run_id.clone(), a.invocation).is_none(),
                "broken attempt history"
            );
            assignments.push(a);
        }
        Ok(assignments)
    }

    pub fn attempt_directories(&self, dir: &Path) -> Result<Vec<AttemptDirectory>> {
        Ok(self
            .assignments(dir)?
            .into_iter()
            .map(|a| AttemptDirectory {
                number: a.number,
                path: dir.join(&a.run_id),
                run_id: a.run_id,
            })
            .collect())
    }

    pub fn rebuild(&self, dir: &Path) -> Result<Coverage> {
        let mut positions = Vec::new();
        let mut offsets = BTreeMap::new();
        for (index, vm) in self.plan.invocations.iter().enumerate() {
            for libc in ["musl", "glibc"] {
                let Some(names) = vm.planned_expected.get(libc) else {
                    continue;
                };
                offsets.insert((index, libc.to_owned()), positions.len());
                positions.extend(names.iter().enumerate().map(|(i, name)| Position {
                    arch: vm.arch.clone(),
                    libc: libc.into(),
                    ordinal: i + 1,
                    name: name.clone(),
                    first: None,
                    later: vec![],
                }));
            }
        }
        let mut coverage = Coverage {
            campaign_id: self.id.clone(),
            plan_id: self.plan_id.clone(),
            assignments: vec![],
            positions,
            started: 0,
            statuses: 0,
            conflicts: vec![],
        };
        for a in self.assignments(dir)? {
            let expected = self.expected(&a)?;
            let vm = &self.plan.invocations[a.invocation];
            let path = dir.join(&a.run_id);
            coverage.assignments.push(a.clone());
            if !path.join("manifest.json").try_exists()?
                || !path.join(format!("{}.log", vm.arch)).try_exists()?
            {
                coverage
                    .conflicts
                    .push(format!("{}: missing launch evidence", a.run_id));
                continue;
            }
            let run = match import::load(&path) {
                Ok(run) => run,
                Err(error) => {
                    coverage.conflicts.push(format!(
                        "{}: unreadable launch evidence: {error:#}",
                        a.run_id
                    ));
                    continue;
                }
            };
            let m = &run.manifest;
            if !(run.id == a.run_id
                && m["campaign_attempt"] == json!(a)
                && run.mode == self.plan.mode
                && m["arch"] == vm.arch
                && m["expected"] == json!(expected)
                && m["source_tree"] == self.plan.source_tree
                && m["revision"] == self.plan.revision
                && m["image_sha256"] == vm.image_sha256
                && m["container_id"] == vm.container_id
                && m["resources"] == json!(vm.resources))
            {
                coverage
                    .conflicts
                    .push(format!("{}: execution identity mismatch", a.run_id));
                continue;
            }
            if m["source_conflict"] == true
                || run.errors.iter().any(|e| {
                    e.contains("start outside LTP group")
                        || e.contains("unexpected start or order")
                        || e.contains("source conflict")
                        || e.contains("artifact conflict")
                        || e.contains("replay conflict")
                        || e.starts_with("summary conflict:")
                        || e.starts_with("mode conflict:")
                        || e == "expected list conflicts with replay"
                })
            {
                coverage
                    .conflicts
                    .push(format!("{}: conflicting execution evidence", a.run_id));
            }
            for evidence in run.attempts.into_iter().filter(|e| e.start.is_some()) {
                let Some(ordinal) = a
                    .ordinals
                    .get(&evidence.libc)
                    .and_then(|v| v.get(evidence.ordinal.wrapping_sub(1)))
                else {
                    coverage
                        .conflicts
                        .push(format!("{}: unexpected start", a.run_id));
                    continue;
                };
                let Some(offset) = offsets.get(&(a.invocation, evidence.libc.clone())) else {
                    coverage
                        .conflicts
                        .push(format!("{}: unplanned libc", a.run_id));
                    continue;
                };
                let p = &mut coverage.positions[*offset + *ordinal - 1];
                if p.name != evidence.name {
                    coverage.conflicts.push(format!(
                        "{}: request name mismatch at {} #{}",
                        a.run_id, evidence.libc, ordinal
                    ));
                    continue;
                }
                let observed = Observation {
                    run_id: run.id.clone(),
                    evidence,
                };
                if p.first.is_none() {
                    p.first = Some(observed);
                } else {
                    p.later.push(observed);
                }
            }
        }
        coverage.started = coverage
            .positions
            .iter()
            .filter(|p| p.first.is_some())
            .count();
        coverage.statuses = coverage
            .positions
            .iter()
            .filter(|p| {
                p.first
                    .iter()
                    .chain(&p.later)
                    .any(|o| o.evidence.exit.is_some())
            })
            .count();
        Ok(coverage)
    }

    pub fn recovery(&self, dir: &Path, current: &ExecutionPlan) -> Result<Vec<Assignment>> {
        ensure!(
            current.id()? == self.plan_id,
            "execution inputs or request order changed; start a new campaign"
        );
        let coverage = self.rebuild(dir)?;
        ensure!(
            coverage.conflicts.is_empty(),
            "unsafe recovery: {:?}",
            coverage.conflicts
        );
        let mut pending = Vec::new();
        for (invocation, vm) in self.plan.invocations.iter().enumerate() {
            let mut ordinals = BTreeMap::new();
            for libc in ["musl", "glibc"] {
                let Some(names) = vm.planned_expected.get(libc) else {
                    continue;
                };
                let missing: Vec<_> = coverage
                    .positions
                    .iter()
                    .filter(|p| {
                        p.arch == vm.arch
                            && p.libc == libc
                            && p.ordinal <= names.len()
                            && p.first.is_none()
                    })
                    .map(|p| p.ordinal)
                    .collect();
                if !missing.is_empty() {
                    ordinals.insert(libc.to_owned(), missing);
                }
            }
            if !ordinals.is_empty() {
                let assignment = Assignment {
                    campaign_id: self.id.clone(),
                    plan_id: self.plan_id.clone(),
                    number: coverage.assignments.len() + pending.len() + 1,
                    run_id: String::new(),
                    resume_from: coverage
                        .assignments
                        .iter()
                        .rev()
                        .find(|a| a.invocation == invocation)
                        .map(|a| a.run_id.clone()),
                    invocation,
                    ordinals,
                };
                self.expected_positions(&assignment)?;
                pending.push(assignment);
            }
        }
        Ok(pending)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn cases(libc: &str, names: &[&str]) -> Cases {
        BTreeMap::from([(
            libc.into(),
            names.iter().map(|name| (*name).into()).collect(),
        )])
    }

    fn invocation(arch: &str, expected: Cases) -> Invocation {
        Invocation {
            arch: arch.into(),
            image_sha256: "image-1".into(),
            container_id: "container-1".into(),
            resources: BTreeMap::from([
                ("FULL_TIMEOUT".into(), "30".into()),
                ("MEM".into(), "1G".into()),
                ("SMP".into(), "1".into()),
            ]),
            planned_expected: expected,
        }
    }

    fn runner_plan(arch: &str, libc: &str, names: &[&str]) -> ExecutionPlan {
        ExecutionPlan {
            version: 1,
            mode: "runner".into(),
            revision: "rev-1".into(),
            source_tree: "tree-1".into(),
            source_digest: format!("{:x}", Sha256::digest(b"source-1")),
            included: vec!["src".into()],
            patches: vec![],
            snapshot: true,
            invocations: vec![invocation(arch, cases(libc, names))],
        }
    }

    fn full_plan() -> ExecutionPlan {
        ExecutionPlan {
            version: 1,
            mode: "full".into(),
            revision: "rev-1".into(),
            source_tree: "tree-1".into(),
            source_digest: format!("{:x}", Sha256::digest(b"source-1")),
            included: vec![],
            patches: vec![],
            snapshot: true,
            invocations: vec![invocation(
                "rv",
                BTreeMap::from([
                    ("musl".into(), vec!["A".into()]),
                    ("glibc".into(), vec!["B".into()]),
                ]),
            )],
        }
    }

    fn runner_log(cases: &[&str]) -> String {
        let mut log = String::from("#### OS COMP TEST GROUP START ltp-musl ####\n");
        for case in cases {
            log.push_str(&format!("RUN LTP CASE {case}\nFAIL LTP CASE {case} : 0\n"));
        }
        log.push_str("#### OS COMP TEST GROUP END ltp-musl ####\n");
        log
    }

    fn summary(
        mode: &str,
        expected: &Cases,
        started: &BTreeMap<&str, usize>,
        complete: bool,
    ) -> Value {
        let mut ltp = serde_json::Map::new();
        for (libc, names) in expected {
            let count = started.get(libc.as_str()).copied().unwrap_or(0);
            ltp.insert(
                libc.clone(),
                json!({
                    "expected": names.len(),
                    "started": count,
                    "statuses": count,
                    "nonzero": 0,
                    "timeouts": 0,
                }),
            );
        }
        json!({
            "mode": mode,
            "complete": complete,
            "ltp": ltp,
            "errors": [],
        })
    }

    fn record_run(
        dir: &Path,
        campaign: &Campaign,
        assignment: &Assignment,
        expected: &Cases,
        log: &str,
        summary: Value,
        manifest_patch: Option<Value>,
    ) -> Result<()> {
        let plan = &campaign.plan;
        let vm = &plan.invocations[assignment.invocation];
        let run = dir.join(&assignment.run_id);
        fs::create_dir_all(&run)?;
        campaign.register(
            dir,
            assignment,
            json!({
                "run_id": assignment.run_id,
                "replay": (plan.mode == "runner").then(|| json!({
                    "libc": expected.keys().next().unwrap(),
                    "cases": ["ignored"],
                })),
            }),
        )?;
        let mut manifest = json!({
            "run_id": assignment.run_id,
            "arch": vm.arch,
            "mode": plan.mode,
            "expected": expected,
            "source_tree": plan.source_tree,
            "revision": plan.revision,
            "image_sha256": vm.image_sha256,
            "container_id": vm.container_id,
            "resources": vm.resources,
            "environment": {"SNAPSHOT": "y"},
            "source_verified": true,
            "campaign_attempt": assignment,
        });
        if let Some(patch) = manifest_patch {
            for (key, value) in patch.as_object().unwrap() {
                manifest[key] = value.clone();
            }
        }
        fs::write(
            run.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        fs::write(run.join(format!("{}.log", vm.arch)), log)?;
        fs::write(
            run.join("summary.json"),
            serde_json::to_vec_pretty(&summary)?,
        )?;
        Ok(())
    }

    #[test]
    fn plan_digest_tracks_inputs_order_and_duplicates() -> Result<()> {
        let base = runner_plan("rv", "musl", &["A", "A", "B"]);
        let id = base.id()?;
        let roundtrip: ExecutionPlan = serde_json::from_value(serde_json::to_value(&base)?)?;
        assert_eq!(roundtrip.id()?, id);
        assert_ne!(runner_plan("rv", "musl", &["A", "B", "A"]).id()?, id);
        assert_ne!(runner_plan("rv", "musl", &["A", "B"]).id()?, id);
        let mut changed_digest = base.clone();
        changed_digest.source_digest = format!("{:x}", Sha256::digest(b"source-2"));
        assert_ne!(changed_digest.id()?, id);
        let mut changed_included = base.clone();
        changed_included.included.push("other".into());
        assert_ne!(changed_included.id()?, id);
        let mut changed_patch = base.clone();
        changed_patch.patches.push("patch-sha".into());
        assert_ne!(changed_patch.id()?, id);
        Ok(())
    }

    #[test]
    fn create_publishes_plan_once_and_open_detects_tampering() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = runner_plan("rv", "musl", &["A"]);
        let campaign = Campaign::create(&dir, "campaign-1".into(), plan.clone())?;
        assert!(Campaign::create(&dir, "campaign-1".into(), plan).is_err());
        let opened = Campaign::open(&dir)?;
        assert_eq!(opened.id, "campaign-1");
        assert_eq!(opened.plan_id, campaign.plan_id);
        assert_eq!(opened.plan, campaign.plan);
        let path = dir.join("campaign.json");
        let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
        value["plan"]["revision"] = json!("tampered");
        fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
        let error = Campaign::open(&dir).unwrap_err();
        assert!(error.to_string().contains("digest mismatch"));
        Ok(())
    }

    #[test]
    fn rebuild_maps_duplicate_positions_and_keeps_first_and_later_attempts() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = runner_plan("rv", "musl", &["A", "A", "B"]);
        let campaign = Campaign::create(&dir, "campaign-1".into(), plan.clone())?;
        let expected = cases("musl", &["A", "A", "B"]);
        let first = Assignment {
            campaign_id: campaign.id.clone(),
            plan_id: campaign.plan_id.clone(),
            number: 1,
            run_id: "run1".into(),
            resume_from: None,
            invocation: 0,
            ordinals: BTreeMap::from([("musl".into(), vec![1, 2, 3])]),
        };
        record_run(
            &dir,
            &campaign,
            &first,
            &expected,
            &runner_log(&["A", "A", "B"]),
            summary("runner", &expected, &BTreeMap::from([("musl", 3)]), true),
            None,
        )?;
        let later = Assignment {
            campaign_id: campaign.id.clone(),
            plan_id: campaign.plan_id.clone(),
            number: 2,
            run_id: "run2".into(),
            resume_from: Some("run1".into()),
            invocation: 0,
            ordinals: BTreeMap::from([("musl".into(), vec![2])]),
        };
        let later_expected = cases("musl", &["A"]);
        record_run(
            &dir,
            &campaign,
            &later,
            &later_expected,
            &runner_log(&["A"]),
            summary(
                "runner",
                &later_expected,
                &BTreeMap::from([("musl", 1)]),
                true,
            ),
            None,
        )?;
        let coverage = campaign.rebuild(&dir)?;
        assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
        assert_eq!(coverage.assignments.len(), 2);
        assert_eq!(
            coverage
                .positions
                .iter()
                .map(|p| (p.ordinal, p.name.as_str()))
                .collect::<Vec<_>>(),
            vec![(1, "A"), (2, "A"), (3, "B")]
        );
        assert_eq!((coverage.started, coverage.statuses), (3, 3));
        assert_eq!(coverage.positions[0].first.as_ref().unwrap().run_id, "run1");
        assert_eq!(coverage.positions[1].first.as_ref().unwrap().run_id, "run1");
        assert_eq!(
            coverage.positions[1]
                .first
                .as_ref()
                .unwrap()
                .evidence
                .ordinal,
            2
        );
        assert!(coverage.positions[0].later.is_empty());
        assert_eq!(coverage.positions[1].later.len(), 1);
        assert_eq!(coverage.positions[1].later[0].run_id, "run2");
        assert_eq!(coverage.positions[2].first.as_ref().unwrap().run_id, "run1");
        Ok(())
    }

    #[test]
    fn recovery_rejects_a_truncated_log_when_summary_records_more_starts() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = runner_plan("rv", "musl", &["A", "A", "B"]);
        let campaign = Campaign::create(&dir, "campaign-1".into(), plan.clone())?;
        let mut first = campaign.recovery(&dir, &plan)?.remove(0);
        first.run_id = "run1".into();
        let expected = &plan.invocations[0].planned_expected;
        record_run(
            &dir,
            &campaign,
            &first,
            expected,
            &runner_log(&["A"]),
            summary("runner", expected, &BTreeMap::from([("musl", 2)]), false),
            None,
        )?;
        let coverage = campaign.rebuild(&dir)?;
        assert_eq!(coverage.started, 1);
        assert!(!coverage.conflicts.is_empty());
        assert!(
            campaign
                .recovery(&dir, &plan)
                .unwrap_err()
                .to_string()
                .contains("unsafe recovery")
        );
        Ok(())
    }

    #[test]
    fn recovery_selects_unstarted_suffix_and_rejects_changed_plans() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = runner_plan("rv", "musl", &["A", "A", "B", "C"]);
        let campaign = Campaign::create(&dir, "campaign-1".into(), plan.clone())?;
        let expected = cases("musl", &["A", "A", "B", "C"]);
        let first = Assignment {
            campaign_id: campaign.id.clone(),
            plan_id: campaign.plan_id.clone(),
            number: 1,
            run_id: "run1".into(),
            resume_from: None,
            invocation: 0,
            ordinals: BTreeMap::from([("musl".into(), vec![1, 2, 3, 4])]),
        };
        record_run(
            &dir,
            &campaign,
            &first,
            &expected,
            &runner_log(&["A", "A"]),
            summary("runner", &expected, &BTreeMap::from([("musl", 2)]), false),
            None,
        )?;
        let coverage = campaign.rebuild(&dir)?;
        assert_eq!((coverage.started, coverage.statuses), (2, 2));
        let pending = campaign.recovery(&dir, &plan)?;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].number, 2);
        assert_eq!(pending[0].ordinals["musl"], vec![3, 4]);
        assert_eq!(pending[0].resume_from.as_deref(), Some("run1"));
        assert!(pending[0].run_id.is_empty());

        let reordered = runner_plan("rv", "musl", &["A", "B", "A", "C"]);
        let error = campaign.recovery(&dir, &reordered).unwrap_err();
        assert!(error.to_string().contains("request order changed"));
        let mut changed_source = plan.clone();
        changed_source.source_digest = format!("{:x}", Sha256::digest(b"other"));
        let error = campaign.recovery(&dir, &changed_source).unwrap_err();
        assert!(error.to_string().contains("changed"));
        Ok(())
    }

    #[test]
    fn full_campaign_dispatches_initial_request_and_rejects_partial_filtering() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = full_plan();
        let campaign = Campaign::create(&dir, "campaign-full".into(), plan.clone())?;
        let pending = campaign.recovery(&dir, &plan)?;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].ordinals["musl"], vec![1]);
        assert_eq!(pending[0].ordinals["glibc"], vec![1]);
        let expected = plan.invocations[0].planned_expected.clone();
        let first = Assignment {
            run_id: "run1".into(),
            ..pending[0].clone()
        };
        let log = "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE A\nFAIL LTP CASE A : \
                   0\n#### OS COMP TEST GROUP END ltp-musl ####\n";
        record_run(
            &dir,
            &campaign,
            &first,
            &expected,
            log,
            summary(
                "full",
                &expected,
                &BTreeMap::from([("musl", 1), ("glibc", 0)]),
                false,
            ),
            None,
        )?;
        let coverage = campaign.rebuild(&dir)?;
        assert_eq!((coverage.started, coverage.statuses), (1, 1));
        let error = campaign.recovery(&dir, &plan).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("cannot filter a full invocation")
        );
        Ok(())
    }

    #[test]
    fn identity_conflict_is_reported_and_legacy_evidence_stays_single_run() -> Result<()> {
        let root = tempdir()?;
        let dir = root.path().join("campaign");
        let plan = runner_plan("rv", "musl", &["A"]);
        let campaign = Campaign::create(&dir, "campaign-1".into(), plan.clone())?;
        let expected = cases("musl", &["A"]);
        let first = Assignment {
            campaign_id: campaign.id.clone(),
            plan_id: campaign.plan_id.clone(),
            number: 1,
            run_id: "run1".into(),
            resume_from: None,
            invocation: 0,
            ordinals: BTreeMap::from([("musl".into(), vec![1])]),
        };
        record_run(
            &dir,
            &campaign,
            &first,
            &expected,
            &runner_log(&["A"]),
            summary("runner", &expected, &BTreeMap::from([("musl", 1)]), true),
            Some(json!({"source_tree": "other"})),
        )?;
        let coverage = campaign.rebuild(&dir)?;
        assert_eq!(coverage.assignments.len(), 1);
        assert_eq!(coverage.started, 0);
        assert_eq!(coverage.conflicts.len(), 1);
        assert!(coverage.conflicts[0].contains("execution identity mismatch"));

        let legacy = dir.join("legacy-run");
        fs::create_dir(&legacy)?;
        fs::write(
            legacy.join("manifest.json"),
            serde_json::to_vec(&json!({
                "run_id": "legacy",
                "arch": "rv",
                "mode": "runner",
                "revision": "old-revision",
                "source_tree": "old-tree",
                "source_verified": true,
                "replay": {"libc": "musl", "cases": ["A"]},
            }))?,
        )?;
        fs::write(legacy.join("rv.log"), runner_log(&["A"]))?;
        fs::write(
            legacy.join("summary.json"),
            serde_json::to_vec(&summary(
                "runner",
                &expected,
                &BTreeMap::from([("musl", 1)]),
                true,
            ))?,
        )?;
        let run = import::load(&legacy)?;
        assert_eq!(run.id, "legacy");
        assert_eq!(run.mode, "runner");
        assert_eq!(run.attempts.len(), 1);
        assert!(run.attempts[0].start.is_some());
        assert!(run.manifest.get("campaign_attempt").is_none());
        let coverage = campaign.rebuild(&dir)?;
        assert_eq!(coverage.assignments.len(), 1);
        Ok(())
    }
}
