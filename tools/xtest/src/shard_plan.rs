use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const ARCHES: [&str; 2] = ["rv", "la"];
pub const LIBCS: [&str; 2] = ["musl", "glibc"];
pub const LTP_DIR: &str = "/ltp/testcases/bin";
pub const APPEND_BYTES: usize = 511;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shard {
    pub arch: String,
    pub selector: String,
    pub log: PathBuf,
    pub recovery_of: String,
}

/// A caller-collected test-image listing. Directories use the same absolute
/// guest paths passed to `image_files`, and names stay in the supplied order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageListing {
    pub image: PathBuf,
    pub files: BTreeMap<String, Vec<String>>,
}

impl ImageListing {
    pub fn new(image: impl Into<PathBuf>) -> Self {
        Self {
            image: image.into(),
            files: BTreeMap::new(),
        }
    }

    pub fn directory(
        mut self,
        directory: impl Into<String>,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.files.insert(
            directory.into(),
            names.into_iter().map(Into::into).collect(),
        );
        self
    }

    pub fn libc(
        self,
        libc: &str,
        scripts: impl IntoIterator<Item = impl Into<String>>,
        cases: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.directory(format!("/{libc}"), scripts)
            .directory(format!("/{libc}{LTP_DIR}"), cases)
    }

    pub fn files(&self, directory: &str) -> &[String] {
        self.files.get(directory).map(Vec::as_slice).unwrap_or(&[])
    }
}

fn is_selector_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.:+-".contains(&byte))
}

pub fn ltp_selector_parts(selector: &str) -> Option<(String, Vec<String>)> {
    let mut parts = selector.splitn(3, ':');
    let head = parts.next()?;
    let libc = parts.next()?;
    let rest = parts.next()?;
    if head != "ltp-batch" || !LIBCS.contains(&libc) {
        return None;
    }
    let cases: Vec<String> = rest.split(',').map(str::to_owned).collect();
    if cases.is_empty() || cases.iter().any(|case| !is_selector_name(case)) {
        return None;
    }
    Some((libc.to_owned(), cases))
}

pub fn ltp_batches(libc: &str, cases: &[String], batch_size: usize) -> Result<Vec<String>> {
    anyhow::ensure!(
        (1..=256).contains(&batch_size),
        "batch size must be 1..=256"
    );
    anyhow::ensure!(LIBCS.contains(&libc), "invalid libc: {libc}");
    let prefix = format!("ltp-batch:{libc}:");
    let capacity = APPEND_BYTES - format!("starryos.test={prefix}").len();
    let mut selectors = Vec::new();
    let mut batch: Vec<&str> = Vec::new();
    let mut used = 0;
    for case in cases {
        let size = case.len();
        if size > capacity {
            bail!("LTP case {libc}:{case} exceeds -append limit of {APPEND_BYTES} bytes");
        }
        if batch.len() == batch_size || (!batch.is_empty() && used + 1 + size > capacity) {
            selectors.push(format!("{prefix}{}", batch.join(",")));
            batch.clear();
            used = 0;
        }
        used += size + if batch.is_empty() { 0 } else { 1 };
        batch.push(case);
    }
    if !batch.is_empty() {
        selectors.push(format!("{prefix}{}", batch.join(",")));
    }
    Ok(selectors)
}

/// Convert a supplied image listing into script and LTP batch shards.
pub fn discover_shards(
    arch: &str,
    listing: &ImageListing,
    batch_size: usize,
) -> Result<Vec<Shard>> {
    let mut shards = Vec::new();
    for libc in LIBCS {
        let script_dir = format!("/{libc}");
        let scripts: Vec<&str> = listing
            .files(&script_dir)
            .iter()
            .map(String::as_str)
            .filter(|name| name.ends_with("_testcode.sh") && *name != "ltp_testcode.sh")
            .collect();
        if scripts.is_empty() {
            bail!(
                "No *_testcode.sh scripts found in /{libc} on {}",
                listing.image.display()
            );
        }
        for script in scripts {
            let label = format!("{arch}-{libc}-{script}");
            shards.push(Shard {
                arch: arch.into(),
                selector: format!("{libc}:{script}"),
                log: PathBuf::from(format!("{label}.log")),
                recovery_of: String::new(),
            });
        }

        let ltp_dir = format!("/{libc}{LTP_DIR}");
        let cases = listing.files(&ltp_dir);
        if cases.is_empty() {
            bail!(
                "No LTP files found in {ltp_dir} on {}",
                listing.image.display()
            );
        }
        let invalid: Vec<&str> = cases
            .iter()
            .filter(|case| !is_selector_name(case))
            .take(5)
            .map(String::as_str)
            .collect();
        if !invalid.is_empty() {
            bail!(
                "Unsupported LTP filename(s) in {ltp_dir}: {}",
                invalid.join(", ")
            );
        }
        for (offset, selector) in ltp_batches(libc, cases, batch_size)?
            .into_iter()
            .enumerate()
        {
            let label = format!("{arch}-ltp-{libc}-batch-{:04}", offset + 1);
            shards.push(Shard {
                arch: arch.into(),
                selector,
                log: PathBuf::from(format!("{label}.log")),
                recovery_of: String::new(),
            });
        }
    }
    Ok(shards)
}

pub fn interleave_shards(tasks_by_arch: &BTreeMap<String, Vec<Shard>>) -> Vec<Shard> {
    let max_tasks = tasks_by_arch.values().map(Vec::len).max().unwrap_or(0);
    let mut used = BTreeSet::new();
    let mut shards = Vec::new();
    for index in 0..max_tasks {
        for arch in ARCHES {
            let Some(task) = tasks_by_arch.get(arch).and_then(|tasks| tasks.get(index)) else {
                continue;
            };
            let mut task = task.clone();
            let overlong = task
                .log
                .file_name()
                .is_some_and(|name| name.as_encoded_bytes().len() > 255);
            if used.contains(&task.log) || overlong {
                let label = format!("{arch}-request-{:06}", index + 1);
                task.log = task.log.with_file_name(format!("{label}.log"));
                let mut suffix = 0;
                while used.contains(&task.log) {
                    suffix += 1;
                    task.log = task.log.with_file_name(format!("{label}-{suffix}.log"));
                }
            }
            used.insert(task.log.clone());
            shards.push(task);
        }
    }
    shards
}

pub fn select_shards<A: AsRef<str>, S: AsRef<str>>(
    tasks_by_arch: &BTreeMap<String, Vec<Shard>>,
    arches: &[A],
    selectors: &[S],
    batch_size: usize,
) -> Result<Vec<Shard>> {
    let mut selected: Vec<Shard> = Vec::new();
    let mut unknown: Vec<&str> = Vec::new();
    for selector in selectors {
        let selector = selector.as_ref();
        let mut matches: Vec<Shard> = Vec::new();
        if let Some(rest) = selector.strip_prefix("ltp:") {
            let parts: Vec<&str> = rest.splitn(2, ':').collect();
            let (libcs, case): (&[&str], &str) = if parts.len() == 1 {
                (&LIBCS, parts[0])
            } else if let Some(index) = LIBCS.iter().position(|libc| *libc == parts[0]) {
                (&LIBCS[index..=index], parts[1])
            } else {
                (&[], "")
            };
            if !case.is_empty() && is_selector_name(case) {
                for arch in arches {
                    let arch = arch.as_ref();
                    let Some(tasks) = tasks_by_arch.get(arch) else {
                        continue;
                    };
                    for libc in libcs {
                        let prefix = format!("ltp-batch:{libc}:");
                        for batch_task in tasks {
                            if !batch_task.selector.starts_with(&prefix) {
                                continue;
                            }
                            if !batch_task.selector[prefix.len()..]
                                .split(',')
                                .any(|name| name == case)
                            {
                                continue;
                            }
                            let label = format!("{arch}-ltp-{libc}-{case}");
                            let selector = ltp_batches(libc, &[case.to_owned()], batch_size)?
                                .into_iter()
                                .next()
                                .context("single LTP case did not produce a batch")?;
                            matches.push(Shard {
                                arch: arch.into(),
                                selector,
                                log: PathBuf::from(format!("{label}.log")),
                                recovery_of: String::new(),
                            });
                            break;
                        }
                    }
                }
            }
        } else if let Some((libc, cases)) = ltp_selector_parts(selector) {
            let batches = ltp_batches(&libc, &cases, batch_size)?;
            for arch in arches {
                let arch = arch.as_ref();
                let prefix = format!("ltp-batch:{libc}:");
                let mut available = BTreeSet::new();
                if let Some(tasks) = tasks_by_arch.get(arch) {
                    for task in tasks {
                        if task.selector.starts_with(&prefix) {
                            available.extend(
                                task.selector[prefix.len()..].split(',').map(str::to_owned),
                            );
                        }
                    }
                }
                if cases.iter().all(|case| available.contains(case)) {
                    for batch in &batches {
                        let digest = format!("{:x}", Sha256::digest(batch.as_bytes()));
                        let label = format!("{arch}-ltp-{libc}-batch-{}", &digest[..12]);
                        matches.push(Shard {
                            arch: arch.into(),
                            selector: batch.clone(),
                            log: PathBuf::from(format!("{label}.log")),
                            recovery_of: String::new(),
                        });
                    }
                }
            }
        } else if selector.starts_with("musl:") || selector.starts_with("glibc:") {
            for arch in arches {
                let arch = arch.as_ref();
                let Some(tasks) = tasks_by_arch.get(arch) else {
                    continue;
                };
                matches.extend(
                    tasks
                        .iter()
                        .filter(|task| task.selector == selector)
                        .cloned(),
                );
            }
        } else {
            for arch in arches {
                let arch = arch.as_ref();
                let Some(tasks) = tasks_by_arch.get(arch) else {
                    continue;
                };
                for libc in LIBCS {
                    let wanted = format!("{libc}:{selector}");
                    matches.extend(tasks.iter().filter(|task| task.selector == wanted).cloned());
                }
            }
        }
        if matches.is_empty() {
            unknown.push(selector);
        } else {
            selected.extend(matches);
        }
    }
    if !unknown.is_empty() {
        let arches = arches
            .iter()
            .map(AsRef::as_ref)
            .collect::<Vec<_>>()
            .join(", ");
        bail!("Unknown selector(s) for {arches}: {}", unknown.join(", "));
    }
    let queued: BTreeMap<String, Vec<Shard>> = arches
        .iter()
        .map(|arch| {
            let arch = arch.as_ref();
            (
                arch.to_owned(),
                selected
                    .iter()
                    .filter(|shard| shard.arch == arch)
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    Ok(interleave_shards(&queued))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shard(arch: &str, selector: &str, log: &str) -> Shard {
        Shard {
            arch: arch.into(),
            selector: selector.into(),
            log: PathBuf::from(log),
            recovery_of: String::new(),
        }
    }

    fn listing_tasks() -> BTreeMap<String, Vec<Shard>> {
        let mut rv_basic = shard("rv", "glibc:basic_testcode.sh", "rv-glibc-basic.log");
        rv_basic.recovery_of = "prior.log:1".into();
        BTreeMap::from([
            (
                "rv".to_owned(),
                vec![
                    shard("rv", "musl:basic_testcode.sh", "rv-musl-basic.log"),
                    rv_basic,
                    shard(
                        "rv",
                        "ltp-batch:musl:open10,openat01,a",
                        "rv-ltp-musl-batch-0001.log",
                    ),
                    shard(
                        "rv",
                        "ltp-batch:musl:a,b,openat01",
                        "rv-ltp-musl-batch-0002.log",
                    ),
                    shard(
                        "rv",
                        "ltp-batch:glibc:open10",
                        "rv-ltp-glibc-batch-0001.log",
                    ),
                ],
            ),
            (
                "la".to_owned(),
                vec![
                    shard("la", "musl:basic_testcode.sh", "la-musl-basic.log"),
                    shard("la", "glibc:basic_testcode.sh", "la-glibc-basic.log"),
                    shard(
                        "la",
                        "ltp-batch:musl:open10,openat01,z",
                        "la-ltp-musl-batch-0001.log",
                    ),
                    shard(
                        "la",
                        "ltp-batch:glibc:open10,openat01",
                        "la-ltp-glibc-batch-0001.log",
                    ),
                ],
            ),
        ])
    }

    #[test]
    fn batches_bound_append_bytes_and_keep_order_and_duplicates() {
        for size in [0, 257] {
            assert!(ltp_batches("musl", &["a".into()], size).is_err());
        }
        for libc in LIBCS {
            let capacity = APPEND_BYTES - format!("starryos.test=ltp-batch:{libc}:").len();
            let cases = vec!["a".repeat(240), "b".repeat(capacity - 241), "c".into()];
            let batches = ltp_batches(libc, &cases, 32).unwrap();
            assert_eq!(format!("starryos.test={}", batches[0]).len(), APPEND_BYTES);
            assert_eq!(&batches[1..], &[format!("ltp-batch:{libc}:c")]);
            let error = ltp_batches(libc, &["z".repeat(capacity + 1)], 32).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "LTP case {libc}:{} exceeds -append limit of 511 bytes",
                    "z".repeat(capacity + 1)
                )
            );
        }

        let cases = vec!["é".repeat(200), "é".repeat(200), "ok".into()];
        assert_eq!(
            ltp_batches("musl", &cases, 32).unwrap(),
            vec![
                format!("ltp-batch:musl:{}", "é".repeat(200)),
                format!("ltp-batch:musl:{},ok", "é".repeat(200)),
            ]
        );
    }

    #[test]
    fn discovery_preserves_supplied_order_duplicates_and_relative_logs() {
        let long = "x".repeat(245);
        let listing = ImageListing::new("/root/testdata/sdcard-la.img")
            .libc(
                "musl",
                [
                    "ltp_testcode.sh",
                    "zeta_testcode.sh",
                    "alpha_testcode.sh",
                    "zeta_testcode.sh",
                ],
                ["a", "b", "c", "a", "a", "c"],
            )
            .libc(
                "glibc",
                ["basic_testcode.sh"],
                [long.as_str(), long.as_str(), "b", "y"],
            );
        let shards = discover_shards("la", &listing, 2).unwrap();
        let selectors: Vec<&str> = shards
            .iter()
            .filter(|shard| shard.selector.starts_with("ltp-batch:"))
            .map(|shard| shard.selector.as_str())
            .collect();
        assert_eq!(
            selectors,
            vec![
                "ltp-batch:musl:a,b".to_owned(),
                "ltp-batch:musl:c,a".to_owned(),
                "ltp-batch:musl:a,c".to_owned(),
                format!("ltp-batch:glibc:{long}"),
                format!("ltp-batch:glibc:{long},b"),
                "ltp-batch:glibc:y".to_owned(),
            ]
        );
        let scripts: Vec<(&str, &str, &str)> = shards
            .iter()
            .filter(|shard| !shard.selector.starts_with("ltp-batch:"))
            .map(|shard| {
                (
                    shard.arch.as_str(),
                    shard.selector.as_str(),
                    shard.log.to_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            scripts,
            vec![
                (
                    "la",
                    "musl:zeta_testcode.sh",
                    "la-musl-zeta_testcode.sh.log"
                ),
                (
                    "la",
                    "musl:alpha_testcode.sh",
                    "la-musl-alpha_testcode.sh.log"
                ),
                (
                    "la",
                    "musl:zeta_testcode.sh",
                    "la-musl-zeta_testcode.sh.log"
                ),
                (
                    "la",
                    "glibc:basic_testcode.sh",
                    "la-glibc-basic_testcode.sh.log"
                ),
            ]
        );
        assert!(shards.iter().all(|shard| !shard.log.is_absolute()));
        assert!(shards.iter().all(|shard| shard.recovery_of.is_empty()));
    }

    #[test]
    fn discovery_errors_keep_legacy_messages_and_limits() {
        let image = "/root/testdata/sdcard-rv.img";
        let missing_scripts = ImageListing::new(image)
            .directory("/musl", ["ltp_testcode.sh", "other.sh"])
            .libc("glibc", ["basic_testcode.sh"], ["a"]);
        assert_eq!(
            discover_shards("rv", &missing_scripts, 32)
                .unwrap_err()
                .to_string(),
            format!("No *_testcode.sh scripts found in /musl on {image}")
        );

        let missing_cases = ImageListing::new(image).libc(
            "musl",
            ["basic_testcode.sh"],
            std::iter::empty::<&str>(),
        );
        assert_eq!(
            discover_shards("rv", &missing_cases, 32)
                .unwrap_err()
                .to_string(),
            format!("No LTP files found in /musl/ltp/testcases/bin on {image}")
        );

        let invalid = ImageListing::new(image).libc(
            "musl",
            ["basic_testcode.sh"],
            [
                "ok",
                "a:b",
                "bad/name",
                "space name",
                "bad,comma",
                "bad!",
                "six?",
                "seven?",
            ],
        );
        assert_eq!(
            discover_shards("rv", &invalid, 32).unwrap_err().to_string(),
            "Unsupported LTP filename(s) in /musl/ltp/testcases/bin: bad/name, space name, \
             bad,comma, bad!, six?"
        );

        let oversized_name = "z".repeat(484);
        let oversized =
            ImageListing::new(image).libc("musl", ["basic_testcode.sh"], [oversized_name.clone()]);
        assert_eq!(
            discover_shards("rv", &oversized, 32)
                .unwrap_err()
                .to_string(),
            format!("LTP case musl:{oversized_name} exceeds -append limit of 511 bytes")
        );
    }

    #[test]
    fn interleave_renames_duplicate_and_overlong_logs_but_keeps_identity() {
        let mut renamed = shard("la", "ltp-batch:musl:a", "same.log");
        renamed.recovery_of = "origin.log:2".into();
        let tasks = BTreeMap::from([
            (
                "rv".to_owned(),
                vec![
                    shard("rv", "musl:a", "same.log"),
                    shard("rv", "glibc:a", "same.log"),
                    shard("rv", "musl:b", "nested/same.log"),
                    shard("rv", "musl:c", &format!("{}.log", "x".repeat(252))),
                    shard("rv", "glibc:c", &format!("{}.log", "y".repeat(251))),
                ],
            ),
            (
                "la".to_owned(),
                vec![renamed, shard("la", "musl:b", "nested/same.log")],
            ),
            (
                "other".to_owned(),
                vec![
                    shard("other", "x:1", "1.log"),
                    shard("other", "x:2", "2.log"),
                    shard("other", "x:3", "3.log"),
                    shard("other", "x:4", "4.log"),
                    shard("other", "x:5", "5.log"),
                    shard("other", "x:6", "6.log"),
                ],
            ),
        ]);
        let result = interleave_shards(&tasks);
        let boundary_name = format!("{}.log", "y".repeat(251));
        assert_eq!(result.len(), 7);
        assert_eq!(
            result
                .iter()
                .map(|item| (
                    item.arch.as_str(),
                    item.selector.as_str(),
                    item.log.to_str().unwrap()
                ))
                .collect::<Vec<_>>(),
            vec![
                ("rv", "musl:a", "same.log"),
                ("la", "ltp-batch:musl:a", "la-request-000001.log"),
                ("rv", "glibc:a", "rv-request-000002.log"),
                ("la", "musl:b", "nested/same.log"),
                ("rv", "musl:b", "nested/rv-request-000003.log"),
                ("rv", "musl:c", "rv-request-000004.log"),
                ("rv", "glibc:c", boundary_name.as_str()),
            ]
        );
        assert_eq!(result[1].recovery_of, "origin.log:2");
    }

    #[test]
    fn select_handles_every_selector_form_and_validation_error() {
        let tasks = listing_tasks();
        let selected = select_shards(
            &tasks,
            &["rv", "la"],
            &[
                "ltp:open10".to_owned(),
                "ltp:musl:openat01".to_owned(),
                "ltp-batch:musl:open10,openat01".to_owned(),
                "ltp-batch:glibc:open10,open10".to_owned(),
                "musl:basic_testcode.sh".to_owned(),
                "basic_testcode.sh".to_owned(),
                "ltp:musl:open10".to_owned(),
                "basic_testcode.sh".to_owned(),
            ],
            32,
        )
        .unwrap();
        let mut logs = BTreeSet::new();
        assert!(selected.iter().all(|shard| logs.insert(shard.log.clone())));
        assert!(selected.iter().all(|shard| !shard.log.is_absolute()));
        assert!(
            selected
                .iter()
                .any(|shard| shard.recovery_of == "prior.log:1")
        );

        let unknown = select_shards(
            &tasks,
            &["rv", "la"],
            &[
                "ltp:missing".to_owned(),
                "ltp:foo:bar".to_owned(),
                "ltp:musl:bad/name".to_owned(),
                "ltp-batch:glibc:nope".to_owned(),
                "ltp-batch:foo:a,b".to_owned(),
                "does_not_exist".to_owned(),
            ],
            32,
        )
        .unwrap_err();
        assert_eq!(
            unknown.to_string(),
            "Unknown selector(s) for rv, la: ltp:missing, ltp:foo:bar, ltp:musl:bad/name, \
             ltp-batch:glibc:nope, ltp-batch:foo:a,b, does_not_exist"
        );

        let oversized = format!("ltp-batch:musl:{}", "z".repeat(484));
        let error = select_shards(&tasks, &["rv"], &[oversized], 32).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "LTP case musl:{} exceeds -append limit of 511 bytes",
                "z".repeat(484)
            )
        );
    }

    #[test]
    fn shard_serde_round_trip_keeps_relative_path() {
        let shard = Shard {
            arch: "rv".into(),
            selector: "ltp-batch:musl:a,a".into(),
            log: PathBuf::from("sub/batch.log"),
            recovery_of: "batch.log:1".into(),
        };
        let json = serde_json::to_value(&shard).unwrap();
        assert_eq!(json["log"], "sub/batch.log");
        let decoded: Shard = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, shard);
        assert_eq!(decoded.clone(), shard);
        assert!(format!("{decoded:?}").contains("ltp-batch:musl:a,a"));
    }
}
