use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, PermissionsExt, symlink},
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::campaign::ExecutionPlan;

use super::{
    InvocationSpec, PrepareOptions, Prepared, RunSpec,
    runtime::{container_id, container_image, resources, status_code, toolchain},
    timing::{TimingEvent, TimingPhase, Timings},
};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(super) struct WorktreeCleanup<'a> {
    pub(super) root: &'a Path,
    pub(super) path: Option<PathBuf>,
}

impl WorktreeCleanup<'_> {
    pub(super) fn disarm(&mut self) {
        self.path = None;
    }
}

impl Drop for WorktreeCleanup<'_> {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            remove_worktree(self.root, &path);
        }
    }
}

fn remove_worktree(root: &Path, path: &Path) {
    let _ = git_os(
        root,
        &[
            OsString::from("worktree"),
            OsString::from("remove"),
            OsString::from("--force"),
            path.as_os_str().to_os_string(),
        ],
        &[],
        None,
    );
    if path.exists() {
        let _ = fs::remove_dir_all(path);
    }
    let _ = git(root, &["worktree", "prune"]);
}

pub(super) fn remove_prepared_worktrees(root: &Path, prepared: &[Prepared]) {
    for item in prepared {
        if let Some(path) = &item.worktree {
            remove_worktree(root, path);
        }
    }
}

fn git_os(
    cwd: &Path,
    args: &[OsString],
    envs: &[(&str, OsString)],
    input: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let mut cmd = Command::new("git");
    cmd.current_dir(cwd).args(args);
    for (key, value) in envs {
        cmd.env(key, value);
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if input.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd.spawn().with_context(|| format!("git {args:?}"))?;
    let write_error = if let Some(bytes) = input {
        let mut stdin = child.stdin.take().context("missing git stdin")?;
        let error = stdin.write_all(bytes).err();
        drop(stdin);
        error
    } else {
        None
    };
    let output = child
        .wait_with_output()
        .with_context(|| format!("git {args:?}"))?;
    ensure!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    if let Some(error) = write_error {
        return Err(error).context("writing git stdin");
    }
    Ok(output.stdout)
}

fn git(cwd: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    git_os(cwd, &args, &[], None)
}

pub(super) fn git_path(root: &Path, name: &str) -> Result<PathBuf> {
    let raw = git(root, &["rev-parse", "--git-path", name])?;
    let text = String::from_utf8(raw)?;
    let path = Path::new(text.trim_end_matches('\n'));
    Ok(if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    })
}

const HASH_BUFFER_BYTES: usize = 1024 * 1024;
const LARGE_HASH_FILE_BYTES: u64 = 1024 * 1024;

fn stream_hash<R: Read>(
    mut reader: R,
    size_hint: Option<u64>,
    hash: &mut Sha256,
) -> io::Result<u64> {
    if !size_hint.is_some_and(|size| size >= LARGE_HASH_FILE_BYTES) {
        return io::copy(&mut reader, hash);
    }
    let mut buffer = vec![0u8; HASH_BUFFER_BYTES];
    let mut total = 0u64;
    loop {
        let count = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        hash.update(&buffer[..count]);
        total += count as u64;
    }
    Ok(total)
}

pub(crate) fn file_hash(path: &Path) -> Result<[u8; 32]> {
    let file = File::open(path)?;
    let size = file.metadata().ok().map(|metadata| metadata.len());
    let mut hash = Sha256::new();
    stream_hash(file, size, &mut hash)?;
    Ok(hash.finalize().into())
}

pub(crate) fn identity(root: &Path, patches: &[PathBuf]) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    hash.update(git(root, &["rev-parse", "HEAD"])?);
    hash.update(Sha256::digest(git(
        root,
        &["diff", "--binary", "--no-ext-diff", "--no-textconv", "HEAD"],
    )?));
    let files = git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    for name in files.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let path = root.join(OsStr::from_bytes(name));
        let meta = path.symlink_metadata()?;
        hash.update(name);
        hash.update([0]);
        hash.update(meta.permissions().mode().to_be_bytes());
        if meta.is_symlink() {
            hash.update(Sha256::digest(path.read_link()?.as_os_str().as_bytes()));
        } else {
            ensure!(meta.is_file(), "unknown source input: {}", path.display());
            hash.update(file_hash(&path)?);
        }
    }
    for path in patches {
        hash.update(file_hash(&root.join(path))?);
    }
    Ok(hash.finalize().into())
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiskIdentity {
    dev: u64,
    ino: u64,
    mode: u32,
    len: u64,
    mtime: i64,
    mtime_nsec: i64,
}

impl DiskIdentity {
    fn from_metadata(metadata: &fs::Metadata) -> Self {
        Self {
            dev: metadata.dev(),
            ino: metadata.ino(),
            mode: metadata.mode(),
            len: metadata.len(),
            mtime: metadata.mtime(),
            mtime_nsec: metadata.mtime_nsec(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiskBaseline {
    pub(super) identity: DiskIdentity,
    pub(super) digest: String,
    pub(super) bytes: u64,
}

fn disk_identity(path: &Path) -> Result<DiskIdentity> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("cannot inspect test image {}", path.display()))?;
    ensure!(
        metadata.file_type().is_file(),
        "test image is not a regular file: {}",
        path.display()
    );
    Ok(DiskIdentity::from_metadata(&metadata))
}

fn hash_disk_stable(path: &Path) -> Result<(DiskIdentity, String, u64)> {
    let before = disk_identity(path)?;
    let mut file =
        File::open(path).with_context(|| format!("cannot open test image {}", path.display()))?;
    let opened_metadata = file.metadata()?;
    ensure!(
        opened_metadata.is_file(),
        "test image is not a regular file: {}",
        path.display()
    );
    let opened = DiskIdentity::from_metadata(&opened_metadata);
    ensure!(
        opened == before,
        "test image changed while opening: {}",
        path.display()
    );
    let mut hash = Sha256::new();
    let bytes = stream_hash(&mut file, Some(before.len), &mut hash)
        .with_context(|| format!("cannot read test image {}", path.display()))?;
    let after_metadata = file.metadata()?;
    let after_file = DiskIdentity::from_metadata(&after_metadata);
    let after_path = disk_identity(path)?;
    ensure!(
        after_file == before && after_path == before && bytes == before.len,
        "test image changed while hashing: {}",
        path.display()
    );
    Ok((before, format!("{:x}", hash.finalize()), bytes))
}

#[derive(Default)]
pub(super) struct DiskDigestCache {
    baselines: BTreeMap<String, DiskBaseline>,
}

impl DiskDigestCache {
    pub(super) fn baseline(
        &mut self,
        arch: &str,
        path: &Path,
        timings: &mut Timings,
    ) -> Result<DiskBaseline> {
        let started = Instant::now();
        if let Some(existing) = self.baselines.get(arch) {
            let identity = disk_identity(path)
                .map_err(|error| error.context("prepared test image changed"))?;
            ensure!(
                identity == existing.identity,
                "prepared test image changed: {} differs from the prepared {arch} baseline",
                path.display()
            );
            timings.push(
                TimingEvent::new(TimingPhase::DiskDigest, started.elapsed()).disk(
                    "prepare",
                    arch,
                    existing.bytes,
                    true,
                ),
            );
            return Ok(existing.clone());
        }
        let (identity, digest, bytes) = hash_disk_stable(path)?;
        timings.push(
            TimingEvent::new(TimingPhase::DiskDigest, started.elapsed())
                .disk("prepare", arch, bytes, false),
        );
        let baseline = DiskBaseline {
            identity,
            digest,
            bytes,
        };
        self.baselines.insert(arch.to_owned(), baseline.clone());
        Ok(baseline)
    }
}

pub(crate) fn uuid_hex() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/uuid")?;
    Ok(id.trim().replace('-', ""))
}

pub(super) fn snapshot(
    root: &Path,
    revision: &str,
    inputs: &[PathBuf],
    out: &Path,
) -> Result<(String, Vec<u8>)> {
    let index = git_path(root, "index")?;
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = out.join(format!(".snapshot-{}-{seq}", std::process::id()));
    fs::create_dir(&tmp)?;
    let result = (|| -> Result<(String, Vec<u8>)> {
        let private = tmp.join("index");
        fs::copy(&index, &private).with_context(|| index.display().to_string())?;
        let envs = [("GIT_INDEX_FILE", private.into_os_string())];
        git_os(
            root,
            &[OsString::from("add"), OsString::from("-u")],
            &envs,
            None,
        )?;
        if !inputs.is_empty() {
            let mut args = vec![
                OsString::from("--literal-pathspecs"),
                OsString::from("add"),
                OsString::from("--"),
            ];
            args.extend(inputs.iter().map(|path| path.as_os_str().to_os_string()));
            git_os(root, &args, &envs, None)?;
        }
        let tree = String::from_utf8(git_os(root, &[OsString::from("write-tree")], &envs, None)?)?
            .trim()
            .to_owned();
        let patch = git_os(
            root,
            &[
                OsString::from("diff"),
                OsString::from("--binary"),
                OsString::from("--no-ext-diff"),
                OsString::from("--no-textconv"),
                OsString::from(revision),
                OsString::from(&tree),
            ],
            &envs,
            None,
        )?;
        Ok((tree, patch))
    })();
    let _ = fs::remove_dir_all(&tmp);
    let (tree, patch) = result?;
    let exclude = git_path(root, "info/exclude")?;
    let contents = if exclude.is_file() {
        fs::read(exclude)?
    } else {
        Vec::new()
    };
    fs::write(out.join("git-exclude"), contents)?;
    Ok((tree, patch))
}

pub(super) fn save_source(
    root: &Path,
    out: &Path,
    tree: &str,
    patch: &[u8],
) -> Result<Map<String, Value>> {
    fs::write(out.join("combined.patch"), patch)?;
    fs::write(
        out.join("source.ls-tree"),
        git(root, &["ls-tree", "-rz", tree])?,
    )?;
    let value = json!({
        "source_tree": tree,
        "source_verified": false,
        "source_checks": {},
        "source_conflict": false,
        "patch": "combined.patch",
        "patch_sha256": sha256_hex(patch),
    });
    Ok(value
        .as_object()
        .context("invalid source metadata")?
        .clone())
}

fn source_status(root: &Path, out: &Path, tree: &str) -> Result<String> {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let index = out.join(format!(".verify-{}-{seq}", std::process::id()));
    let envs = [("GIT_INDEX_FILE", index.clone().into_os_string())];
    let run = |args: &[&str]| {
        let args: Vec<_> = args.iter().map(OsString::from).collect();
        git_os(root, &args, &envs, None)
    };
    let result = (|| -> Result<String> {
        run(&["read-tree", tree])?;
        run(&["add", "-u"])?;
        if std::str::from_utf8(&run(&["write-tree"])?)?.trim() != tree {
            return Ok("conflict".into());
        }
        if !run(&["ls-files", "--others", "--exclude-standard", "-z"])?.is_empty() {
            return Ok("untracked".into());
        }
        Ok("verified".into())
    })();
    let _ = fs::remove_file(index);
    result
}

pub(super) fn check_source(inputs: &mut Value, root: &Path, out: &Path, phase: &str) -> String {
    let status = inputs
        .get("source_tree")
        .and_then(Value::as_str)
        .filter(|tree| !tree.is_empty())
        .and_then(|tree| source_status(root, out, tree).ok())
        .unwrap_or_else(|| "unknown".into());
    let mut status = status;
    {
        let checks = inputs
            .as_object_mut()
            .expect("inputs must be an object")
            .entry("source_checks")
            .or_insert_with(|| json!({}));
        if !checks.is_object() {
            *checks = json!({});
        }
        let checks = checks.as_object_mut().unwrap();
        if status == "untracked" && checks.values().any(|value| value == "verified") {
            status = "conflict".into();
        }
        checks.insert(phase.into(), json!(status));
    }
    if status == "conflict" {
        inputs["source_conflict"] = json!(true);
    }
    let verified = phase == "end"
        && inputs.get("source_conflict") != Some(&json!(true))
        && inputs["source_checks"]
            .as_object()
            .is_some_and(|checks| checks.values().all(|value| value == "verified"));
    inputs["source_verified"] = json!(verified);
    status
}

fn apply_patch(root: &Path, patch: &[u8]) -> Result<()> {
    git_os(
        root,
        &[
            OsString::from("apply"),
            OsString::from("--index"),
            OsString::from("-"),
        ],
        &[],
        Some(patch),
    )
    .map(|_| ())
}

pub(crate) fn prepare_scan(root: &Path, out: &Path, included: &[PathBuf]) -> Result<Value> {
    let revision = String::from_utf8(git(root, &["rev-parse", "HEAD"])?)?;
    let revision = revision.trim();
    let (tree, patch) = snapshot(root, revision, included, out)?;
    let image = container_image(root)?;
    let id = container_id(&image).context("cannot identify container image")?;
    let mut inputs = Value::Object(save_source(root, out, &tree, &patch)?);
    inputs["revision"] = json!(revision);
    inputs["included"] = json!(included);
    inputs["container"] = json!(image);
    inputs["container_id"] = json!(id);
    inputs["parent_run_id"] = json!(env::var("XTEST_PARENT_RUN_ID")?);
    let status = check_source(&mut inputs, root, out, "prepared");
    ensure!(
        matches!(status.as_str(), "verified" | "untracked"),
        "cannot verify prepared source"
    );
    crate::campaign::publish(&out.join("inputs.json"), &inputs)?;
    Ok(inputs)
}

#[derive(Default)]
pub(super) struct RunContext {
    pub(super) disks: DiskDigestCache,
    pub(super) timings: Timings,
}

pub(super) struct PreparedInvocation {
    pub(super) work_root: PathBuf,
    pub(super) inputs: Value,
    pub(super) baseline: DiskBaseline,
}

pub(super) fn prepare_invocation(
    root: &Path,
    spec: &RunSpec,
    invocation: &InvocationSpec,
    out: &Path,
    options: PrepareOptions<'_>,
    context: &mut RunContext,
) -> Result<PreparedInvocation> {
    let PrepareOptions {
        parent_run_id,
        quiet,
        worktree_to_stdout,
        probe,
    } = options;
    fs::create_dir(out).with_context(|| out.display().to_string())?;
    let revision = String::from_utf8(git(root, &["rev-parse", "HEAD"])?)?
        .trim()
        .to_owned();
    let untracked = String::from_utf8(git(
        root,
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?)?;
    let untracked: Vec<_> = untracked
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    let included: Vec<_> = spec
        .inputs
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let mut inputs = json!({
        "untracked": untracked,
        "included": included,
        "patches": [],
        "profile": spec.profile,
        "timing_exclusive": spec.timing_exclusive,
    });
    let (mut tree, mut base) = snapshot(root, &revision, &spec.inputs, out)?;
    let mut work_root = root.to_path_buf();
    let mut worktree_cleanup = None;
    if !spec.patches.is_empty() {
        let name = out
            .file_name()
            .context("missing evidence directory name")?
            .to_string_lossy();
        work_root = root
            .parent()
            .context("repository root has no parent")?
            .join(format!("starryos-{name}"));
        inputs["worktree"] = json!(work_root.display().to_string());
        if !quiet {
            if worktree_to_stdout {
                println!("工作树：{}", work_root.display());
            } else {
                eprintln!("工作树：{}", work_root.display());
            }
        }
        git(
            root,
            &[
                "worktree",
                "add",
                "--detach",
                work_root.to_str().context("non-UTF-8 worktree path")?,
                &revision,
            ],
        )?;
        worktree_cleanup = Some(WorktreeCleanup {
            root,
            path: Some(work_root.clone()),
        });
        fs::write(out.join("base.patch"), &base)?;
        if !base.is_empty() {
            apply_patch(&work_root, &base)?;
        }
        for (index, path) in spec.patches.iter().enumerate() {
            let source = if path.is_absolute() {
                path.clone()
            } else {
                root.join(path)
            };
            let data = fs::read(&source).with_context(|| source.display().to_string())?;
            let name = format!("candidate-{index}.patch");
            fs::write(out.join(&name), &data)?;
            inputs["patches"].as_array_mut().unwrap().push(json!({
                "source": source.canonicalize()?.display().to_string(),
                "file": name,
                "sha256": sha256_hex(&data),
            }));
            fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
            apply_patch(&work_root, &data)?;
        }
        (tree, base) = snapshot(&work_root, &revision, &[], out)?;
    }
    let source = save_source(&work_root, out, &tree, &base)?;
    let object = inputs.as_object_mut().unwrap();
    object.extend(source);
    object.insert("run_id".into(), json!(uuid_hex()?));
    object.insert(
        "parent_run_id".into(),
        parent_run_id.map_or(Value::Null, |id| json!(id)),
    );
    object.insert("resume_from".into(), Value::Null);
    object.insert("attempt".into(), json!(1));
    object.insert("revision".into(), json!(revision));
    check_source(&mut inputs, &work_root, out, "prepared");
    let disk = Path::new("testdata").join(format!("sdcard-{}.img", invocation.arch));
    let disk = work_root.join(&disk);
    if !disk.exists() {
        let main = git(root, &["worktree", "list", "--porcelain", "-z"])?;
        let first = main.split(|&b| b == 0).next().unwrap_or_default();
        let first = first
            .strip_prefix(b"worktree ")
            .context("cannot locate main worktree")?;
        let first = first.strip_suffix(b"\n").unwrap_or(first);
        let main = PathBuf::from(OsStr::from_bytes(first));
        fs::create_dir_all(disk.parent().unwrap())?;
        fs::hard_link(
            main.join("testdata")
                .join(format!("sdcard-{}.img", invocation.arch)),
            &disk,
        )
        .with_context(|| format!("linking test image {}", disk.display()))?;
    }
    if let Some(probe) = probe {
        let libc = invocation.libc.as_deref().context("missing probe libc")?;
        let source = if probe.source.is_absolute() {
            probe.source.clone()
        } else {
            root.join(&probe.source)
        };
        let data = fs::read(&source).with_context(|| source.display().to_string())?;
        if probe.guest {
            fs::write(out.join("guest.sh"), &data)?;
            inputs["guest_sha256"] = json!(sha256_hex(&data));
            inputs["replay"] = json!({"libc": libc, "cases": []});
        } else {
            ensure!(
                probe.cflags.iter().all(|flag| !flag.is_empty()),
                "probe cflags must be non-empty strings"
            );
            let file = if probe.source.extension().is_some_and(|ext| ext == "c") {
                "probe.c"
            } else {
                "guest.sh"
            };
            fs::write(out.join(file), &data)?;
            let mut archived = json!({
                "source": source.canonicalize()?.display().to_string(),
                "file": file,
                "sha256": sha256_hex(&data),
            });
            if !probe.cflags.is_empty() {
                archived["cflags"] = json!(probe.cflags);
            }
            inputs["replay"] = json!({
                "libc": libc,
                "cases": [],
                "probe": archived,
            });
        }
    } else if let Some(libc) = &invocation.libc {
        inputs["replay"] = json!({"libc": libc, "cases": invocation.cases});
    }
    let disks = &mut context.disks;
    let timings = &mut context.timings;
    let baseline = disks.baseline(invocation.arch.as_str(), &disk, timings)?;
    inputs["image_sha256"] = Value::String(baseline.digest.clone());
    fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
    if let Some(cleanup) = worktree_cleanup.as_mut() {
        cleanup.disarm();
    }
    Ok(PreparedInvocation {
        work_root,
        inputs,
        baseline,
    })
}

fn full_plan_command(spec: &RunSpec, root: &Path, arch: &str) -> Command {
    let mut command = Command::new("bash");
    command.current_dir(root).arg("scripts/container.sh");
    if let Some(profile) = spec.profile.as_deref() {
        command.arg("env").arg(format!("LTP_PROFILE={profile}"));
    }
    command.args(["python3", "-B", "scripts/full_run.py", "--plan", arch]);
    command
}

pub(super) fn identify(
    spec: &RunSpec,
    invocation: &InvocationSpec,
    out: &Path,
    work_root: &Path,
    mut inputs: Value,
    baseline: DiskBaseline,
) -> Result<Prepared> {
    let image = container_image(work_root)?;
    let identity = container_id(&image);
    let toolchain = toolchain(work_root)?;
    let resource = resources(spec.timeout, spec.profile.as_deref());
    if identity.is_none()
        || inputs.get("image_sha256").is_none_or(Value::is_null)
        || inputs.get("source_conflict") == Some(&json!(true))
    {
        bail!("cannot identify execution inputs");
    }
    let expected = if spec.mode == "runner" {
        let libc = invocation.libc.clone().context("missing replay libc")?;
        BTreeMap::from([(libc, invocation.cases.clone())])
    } else {
        let output = full_plan_command(spec, work_root, &invocation.arch)
            .output()
            .context("discovering full plan")?;
        ensure!(
            output.status.success(),
            "full plan discovery failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        serde_json::from_slice(&output.stdout).context("invalid full plan from container")?
    };
    let worktree = inputs
        .get("worktree")
        .and_then(Value::as_str)
        .map(PathBuf::from);
    let object = inputs.as_object_mut().unwrap();
    object.insert("arch".into(), json!(invocation.arch));
    object.insert("container_id".into(), json!(identity.unwrap()));
    object.insert("planned_expected".into(), json!(expected));
    object.insert("resources".into(), json!(resource));
    fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
    let disk = work_root
        .join("testdata")
        .join(format!("sdcard-{}.img", invocation.arch));
    Ok(Prepared {
        out: out.to_path_buf(),
        root: work_root.to_path_buf(),
        worktree,
        inputs: Some(inputs),
        image,
        toolchain,
        resources: resource,
        disk,
        disk_baseline: baseline,
    })
}

fn discover_public_plan(
    spec: &RunSpec,
    root: &Path,
    arch: &str,
) -> Result<BTreeMap<String, Vec<String>>> {
    let output = full_plan_command(spec, root, arch)
        .output()
        .with_context(|| format!("无法运行 {arch} 公开盘的 LTP 用例发现命令"))?;
    ensure!(
        output.status.success(),
        "{arch} 公开盘的 LTP 用例发现命令失败（退出码 {}）：{}",
        status_code(output.status),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    serde_json::from_slice(&output.stdout)
        .with_context(|| format!("{arch} 公开盘的 LTP 用例发现结果不是合法 JSON"))
}

pub(super) fn preflight_runner_cases(spec: &RunSpec, prepared: &[Prepared]) -> Result<()> {
    if spec.mode != "runner" {
        return Ok(());
    }
    let mut plans: BTreeMap<String, Result<BTreeMap<String, Vec<String>>, String>> =
        BTreeMap::new();
    let mut missing = Vec::new();
    let mut seen_missing = BTreeSet::new();
    let mut discovery_errors = Vec::new();
    let mut seen_errors = BTreeSet::new();
    for (index, invocation) in spec.invocations.iter().enumerate() {
        let arch = invocation.arch.as_str();
        if !plans.contains_key(arch) {
            let result = discover_public_plan(spec, &prepared[index].root, arch)
                .map_err(|error| format!("{error:#}"));
            plans.insert(arch.to_owned(), result);
        }
        let plan = match plans.get(arch).unwrap() {
            Ok(plan) => plan,
            Err(error) => {
                if seen_errors.insert(error.clone()) {
                    discovery_errors.push(error.clone());
                }
                continue;
            }
        };
        let libc = invocation
            .libc
            .as_deref()
            .context("missing replay libc while checking public LTP cases")?;
        let available: BTreeSet<&str> = plan
            .get(libc)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        for name in &invocation.cases {
            if !available.contains(name.as_str())
                && seen_missing.insert((arch.to_owned(), libc.to_owned(), name.clone()))
            {
                missing.push(format!("[{arch} {libc}] {name}"));
            }
        }
    }
    if missing.is_empty() && discovery_errors.is_empty() {
        return Ok(());
    }
    let mut lines = Vec::new();
    if !missing.is_empty() {
        lines.push(format!(
            "run 预检失败：请求的 LTP 用例在公开盘对应架构/libc 中缺失（共 {} 项）：",
            missing.len()
        ));
        lines.extend(missing.into_iter().map(|item| format!("- {item}")));
    }
    if !discovery_errors.is_empty() {
        lines.push("run 预检失败：无法发现公开盘的 LTP 用例清单：".to_owned());
        lines.extend(discovery_errors.into_iter().map(|item| format!("- {item}")));
    }
    bail!(lines.join("\n"));
}

fn copy_dir(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        let meta = entry.file_type()?;
        if meta.is_dir() {
            copy_dir(&from, &to)?;
        } else if meta.is_symlink() {
            symlink(fs::read_link(&from)?, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

pub(super) fn move_dir(source: &Path, target: &Path) -> Result<()> {
    match fs::rename(source, target) {
        Ok(()) => Ok(()),
        Err(error) if error.raw_os_error() == Some(18) => {
            copy_dir(source, target)?;
            fs::remove_dir_all(source)?;
            Ok(())
        }
        Err(error) => Err(error)
            .with_context(|| format!("moving {} to {}", source.display(), target.display())),
    }
}

fn verify_disk_image(
    path: &Path,
    baseline: &DiskBaseline,
    expected: &str,
    arch: &str,
    timings: &mut Timings,
) -> Result<()> {
    let started = Instant::now();
    ensure!(
        baseline.digest == expected,
        "prepared test image changed: baseline digest mismatch for {arch}"
    );
    let (identity, digest, bytes) =
        hash_disk_stable(path).map_err(|error| error.context("prepared test image changed"))?;
    timings.push(
        TimingEvent::new(TimingPhase::DiskDigest, started.elapsed())
            .disk("launch", arch, bytes, false),
    );
    ensure!(
        digest == expected && digest == baseline.digest,
        "prepared test image changed: content digest differs for {arch}"
    );
    ensure!(
        identity == baseline.identity,
        "prepared test image changed: file identity or metadata differs for {arch}"
    );
    Ok(())
}

pub(super) fn verify_launch_inputs(
    prepared: &Prepared,
    plan: &ExecutionPlan,
    index: usize,
    timings: &mut Timings,
) -> Result<()> {
    let invocation = &plan.invocations[index];
    ensure!(
        container_image(&prepared.root)? == prepared.image,
        "prepared container changed"
    );
    ensure!(
        container_id(&prepared.image).as_deref() == Some(invocation.container_id.as_str()),
        "prepared container changed"
    );
    verify_disk_image(
        &prepared.disk,
        &prepared.disk_baseline,
        invocation.image_sha256.as_str(),
        invocation.arch.as_str(),
        timings,
    )?;
    ensure!(
        prepared.resources == invocation.resources,
        "prepared resources changed"
    );
    Ok(())
}
