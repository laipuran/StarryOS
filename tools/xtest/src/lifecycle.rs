use std::{
    collections::BTreeMap,
    env,
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::Write,
    os::unix::{
        ffi::OsStrExt,
        fs::{PermissionsExt, symlink},
        process::ExitStatusExt,
    },
    path::{Path, PathBuf},
    process::{Command, ExitCode, ExitStatus, Stdio},
    sync::atomic::{AtomicI32, AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::{
    campaign::{Campaign, ExecutionPlan},
    probe::Builtin,
    resources::{PortRequest, VmRequest, host_pool, memory_bytes},
};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvocationSpec {
    pub arch: String,
    pub libc: Option<String>,
    pub cases: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ProbeOptions {
    pub source: PathBuf,
    pub guest: bool,
    pub cflags: Vec<String>,
}

pub(crate) struct ProbeRun<'a> {
    pub arch: &'a str,
    pub libc: &'a str,
    pub parent_run_id: Option<&'a str>,
    pub limits: Option<(Builtin, Instant)>,
}

fn deserialize_profile<'de, D>(deserializer: D) -> std::result::Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let profile = Option::<String>::deserialize(deserializer)?;
    if let Some(value) = &profile
        && value != "contest"
    {
        return Err(<D::Error as serde::de::Error>::custom(format!(
            "invalid LTP profile: {value}"
        )));
    }
    Ok(profile)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunSpec {
    pub mode: String,
    pub invocations: Vec<InvocationSpec>,
    pub inputs: Vec<PathBuf>,
    pub patches: Vec<PathBuf>,
    pub timeout: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_profile")]
    pub profile: Option<String>,
    #[serde(default)]
    pub timing_exclusive: bool,
}

impl RunSpec {
    fn validate(&self) -> Result<()> {
        ensure!(
            self.profile
                .as_deref()
                .is_none_or(|profile| profile == "contest"),
            "invalid LTP profile: {}",
            self.profile.as_deref().unwrap_or_default()
        );
        Ok(())
    }
}

struct Prepared {
    out: PathBuf,
    root: PathBuf,
    inputs: Option<Value>,
    image: String,
    toolchain: String,
    resources: BTreeMap<String, String>,
}

pub(crate) mod signals {
    use super::*;

    static LAST: AtomicI32 = AtomicI32::new(0);

    extern "C" fn handler(signum: i32) {
        let _ = LAST.compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst);
    }

    unsafe extern "C" {
        fn signal(signum: i32, handler: Option<extern "C" fn(i32)>) -> Option<extern "C" fn(i32)>;
        fn kill(pid: i32, sig: i32) -> i32;
    }

    pub fn install() {
        unsafe {
            signal(1, Some(handler));
            signal(2, Some(handler));
            signal(15, Some(handler));
        }
    }

    pub fn reset() {
        LAST.store(0, Ordering::SeqCst);
    }

    pub fn received() -> i32 {
        LAST.load(Ordering::SeqCst)
    }

    pub fn send(pid: u32, sig: i32) {
        unsafe {
            kill(pid as i32, sig);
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

fn git_path(root: &Path, name: &str) -> Result<PathBuf> {
    let raw = git(root, &["rev-parse", "--git-path", name])?;
    let text = String::from_utf8(raw)?;
    let path = Path::new(text.trim_end_matches('\n'));
    Ok(if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    })
}

pub(crate) fn file_hash(path: &Path) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    std::io::copy(&mut File::open(path)?, &mut hash)?;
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

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn sha256_file(path: &Path) -> Option<String> {
    let mut hash = Sha256::new();
    let mut file = File::open(path).ok()?;
    std::io::copy(&mut file, &mut hash).ok()?;
    Some(format!("{:x}", hash.finalize()))
}

pub(crate) fn uuid_hex() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/uuid")?;
    Ok(id.trim().replace('-', ""))
}

fn snapshot(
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

fn save_source(root: &Path, out: &Path, tree: &str, patch: &[u8]) -> Result<Map<String, Value>> {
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

fn check_source(inputs: &mut Value, root: &Path, out: &Path, phase: &str) -> String {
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

pub(crate) fn container_image(root: &Path) -> Result<String> {
    let output = Command::new("bash")
        .current_dir(root)
        .args(["scripts/container.sh", "--print-image"])
        .output()
        .context("reading container image")?;
    ensure!(
        output.status.success(),
        "container image lookup failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn first_line(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

pub(crate) fn container_id(image: &str) -> Option<String> {
    let mut command = Command::new("docker");
    command.args(["image", "inspect", "--format", "{{.Id}}", image]);
    let value = first_line(&mut command)?;
    Regex::new(r"^sha256:[0-9a-f]{64}$")
        .unwrap()
        .is_match(&value)
        .then_some(value)
}

fn toolchain(root: &Path) -> Result<String> {
    let text = fs::read_to_string(root.join("rust-toolchain.toml"))?;
    let regex = Regex::new(r#"(?m)^channel = "([^"]+)""#).unwrap();
    Ok(regex.captures(&text).context("missing toolchain channel")?[1].to_owned())
}

fn resources(timeout: Option<u32>, profile: Option<&str>) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for (key, default) in [
        ("FULL_TIMEOUT", "86400"),
        ("HOSTFWD_PORT", ""),
        ("MEM", "1G"),
        ("SMP", "1"),
    ] {
        let value = if let ("FULL_TIMEOUT", Some(seconds)) = (key, timeout) {
            seconds.to_string()
        } else {
            env::var(key).unwrap_or_else(|_| default.into())
        };
        values.insert(key.into(), value);
    }
    if let Some(profile) = profile {
        values.insert("LTP_PROFILE".into(), profile.into());
    }
    values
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

fn prepare_invocation(
    root: &Path,
    spec: &RunSpec,
    invocation: &InvocationSpec,
    out: &Path,
    parent_run_id: Option<&str>,
    progress: bool,
    probe: Option<&ProbeOptions>,
) -> Result<(PathBuf, Value)> {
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
        if progress {
            println!("Worktree: {}", work_root.display());
        } else {
            eprintln!("Worktree: {}", work_root.display());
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
    inputs["image_sha256"] = sha256_file(&disk).map_or(Value::Null, Value::String);
    fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
    Ok((work_root, inputs))
}

fn identify(
    spec: &RunSpec,
    invocation: &InvocationSpec,
    out: &Path,
    work_root: &Path,
    mut inputs: Value,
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
        let mut plan = Command::new("bash");
        plan.current_dir(work_root).arg("scripts/container.sh");
        if let Some(profile) = spec.profile.as_deref() {
            plan.arg("env").arg(format!("LTP_PROFILE={profile}"));
        }
        let output = plan
            .args([
                "python3",
                "-B",
                "scripts/full_run.py",
                "--plan",
                &invocation.arch,
            ])
            .output()
            .context("discovering full plan")?;
        ensure!(
            output.status.success(),
            "full plan discovery failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        serde_json::from_slice(&output.stdout).context("invalid full plan from container")?
    };
    let object = inputs.as_object_mut().unwrap();
    object.insert("arch".into(), json!(invocation.arch));
    object.insert("container_id".into(), json!(identity.unwrap()));
    object.insert("planned_expected".into(), json!(expected));
    object.insert("resources".into(), json!(resource));
    fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
    Ok(Prepared {
        out: out.to_path_buf(),
        root: work_root.to_path_buf(),
        inputs: Some(inputs),
        image,
        toolchain,
        resources: resource,
    })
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

fn move_dir(source: &Path, target: &Path) -> Result<()> {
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

fn verify_launch_inputs(prepared: &Prepared, plan: &ExecutionPlan, index: usize) -> Result<()> {
    let invocation = &plan.invocations[index];
    ensure!(
        container_image(&prepared.root)? == prepared.image,
        "prepared container changed"
    );
    ensure!(
        container_id(&prepared.image).as_deref() == Some(invocation.container_id.as_str()),
        "prepared container changed"
    );
    let disk = prepared
        .root
        .join("testdata")
        .join(format!("sdcard-{}.img", invocation.arch));
    ensure!(
        sha256_file(&disk).as_deref() == Some(invocation.image_sha256.as_str()),
        "prepared test image changed"
    );
    ensure!(
        prepared.resources == invocation.resources,
        "prepared resources changed"
    );
    Ok(())
}

pub(crate) fn status_code(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

pub(crate) fn run_supervised(command: Command) -> Result<ExitStatus> {
    run_supervised_with(command, None, Command::spawn)
}

pub(crate) fn run_supervised_with(
    mut command: Command,
    deadline: Option<Instant>,
    spawn: impl FnOnce(&mut Command) -> std::io::Result<std::process::Child>,
) -> Result<ExitStatus> {
    ensure!(
        deadline.is_none_or(|end| Instant::now() < end),
        "probe timeout before launch"
    );
    let mut child = spawn(&mut command).context("starting execution")?;
    let pid = child.id();
    let mut forwarded = 0;
    let mut kill_after: Option<Instant> = None;
    let mut timed_out = false;
    let result = (|| -> Result<ExitStatus> {
        loop {
            if let Some(status) = child.try_wait()? {
                ensure!(!timed_out, "probe timeout");
                return Ok(status);
            }
            timed_out |= deadline.is_some_and(|end| Instant::now() >= end);
            let signal = if timed_out { 15 } else { signals::received() };
            if signal != 0 && signal != forwarded {
                signals::send(pid, signal);
                forwarded = signal;
                kill_after = Some(Instant::now() + Duration::from_secs(15));
            }
            if let Some(deadline) = kill_after
                && Instant::now() >= deadline
            {
                signals::send(pid, 9);
                kill_after = None;
            }
            thread::sleep(Duration::from_millis(20));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

pub fn execute(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
) -> Result<ExitCode> {
    let id = uuid_hex()?;
    let stage = Path::new("/tmp/opencode").join(format!("campaign-{}", id));
    fs::create_dir_all(stage.parent().unwrap())?;
    fs::create_dir(&stage).with_context(|| stage.display().to_string())?;
    let code = execute_in(root, spec, recover, parent_run_id, stage)?;
    Ok(ExitCode::from(code as u8))
}

pub(crate) fn execute_in(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    stage: PathBuf,
) -> Result<i32> {
    execute_in_mode(root, spec, recover, parent_run_id, stage, true)
}

pub(crate) fn execute_in_quiet(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    stage: PathBuf,
) -> Result<i32> {
    execute_in_mode(root, spec, recover, parent_run_id, stage, false)
}

fn execute_in_mode(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    stage: PathBuf,
    progress: bool,
) -> Result<i32> {
    spec.validate()?;
    ensure!(
        matches!(spec.mode.as_str(), "runner" | "full"),
        "invalid execution mode"
    );
    ensure!(!spec.invocations.is_empty(), "empty campaign");
    if recover.is_none() && parent_run_id.is_none() {
        bail!("missing parent task");
    }
    if !stage.exists() {
        fs::create_dir_all(stage.parent().context("stage has no parent")?)?;
        fs::create_dir(&stage).with_context(|| stage.display().to_string())?;
    }
    let dir = match recover {
        Some(path) => path.canonicalize()?,
        None => stage.clone(),
    };
    let _lease = File::open(&dir)?;
    _lease.try_lock().context("campaign is busy")?;
    let existing = if recover.is_some() {
        let campaign = Campaign::open(&dir)?;
        let coverage = campaign.rebuild(&dir)?;
        ensure!(
            coverage.conflicts.is_empty(),
            "unsafe recovery: {:?}",
            coverage.conflicts
        );
        Some(campaign)
    } else {
        None
    };
    signals::reset();
    signals::install();
    let initial = identity(root, &spec.patches)?;
    let stage_name = stage
        .file_name()
        .context("stage has no name")?
        .to_string_lossy()
        .into_owned();
    let mut prepared = Vec::new();
    for (index, invocation) in spec.invocations.iter().enumerate() {
        if let Some(code) = interrupted() {
            return Ok(code);
        }
        let out = stage.join(format!("{stage_name}-{index}"));
        let (work_root, inputs) = prepare_invocation(
            root,
            spec,
            invocation,
            &out,
            parent_run_id.as_deref(),
            progress,
            None,
        )?;
        ensure!(
            identity(root, &spec.patches)? == initial,
            "source changed during preparation"
        );
        let invocation_prepared = identify(spec, invocation, &out, &work_root, inputs)?;
        ensure!(
            identity(root, &spec.patches)? == initial,
            "source changed during preparation"
        );
        prepared.push(invocation_prepared);
    }
    let values: Vec<Value> = prepared
        .iter()
        .map(|item| item.inputs.clone().context("missing prepared inputs"))
        .collect::<Result<_>>()?;
    let plan = ExecutionPlan::prepared(&spec.mode, initial, &values)?;
    let campaign = if let Some(campaign) = existing {
        campaign
    } else {
        let id = values[0]["parent_run_id"]
            .as_str()
            .context("missing parent task")?;
        Campaign::create(&dir, id.into(), plan.clone())?
    };
    if progress {
        println!("Campaign: {}", dir.display());
    } else {
        eprintln!("Campaign: {}", dir.display());
    }
    let pending = campaign.recovery(&dir, &plan)?;
    for mut assignment in pending {
        if let Some(code) = interrupted() {
            return Ok(code);
        }
        ensure!(
            identity(root, &spec.patches)? == initial,
            "source changed before launch"
        );
        let index = assignment.invocation;
        let invocation = &spec.invocations[index];
        let mut inputs = prepared[index]
            .inputs
            .take()
            .context("invocation already launched")?;
        let id = inputs["run_id"]
            .as_str()
            .context("missing run ID")?
            .to_owned();
        ensure!(
            id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid run ID"
        );
        assignment.run_id = id.clone();
        campaign.validate_assignment(&assignment)?;
        verify_launch_inputs(&prepared[index], &plan, index)?;
        let item = &prepared[index];
        ensure!(
            !matches!(
                check_source(&mut inputs, &item.root, &item.out, "launch").as_str(),
                "conflict" | "unknown"
            ),
            "prepared source changed or cannot be verified"
        );
        if let Some(code) = interrupted() {
            return Ok(code);
        }
        let port = match (
            invocation.arch.as_str(),
            item.resources["HOSTFWD_PORT"].as_str(),
        ) {
            ("la", "") => PortRequest::Auto,
            ("la", value) => PortRequest::Fixed(value.parse().context("invalid HOSTFWD_PORT")?),
            _ => PortRequest::Disabled,
        };
        let memory = memory_bytes(&item.resources["MEM"])?;
        let request = if spec.timing_exclusive {
            VmRequest::timing_exclusive(memory, port)
        } else {
            VmRequest::normal(memory, port)
        };
        let lease = host_pool()?.try_acquire_vm(request)?;
        let out = dir.join(&id);
        ensure!(
            !out.exists(),
            "run directory already exists: {}",
            out.display()
        );
        move_dir(&prepared[index].out, &out)?;
        campaign.register(&dir, &assignment, inputs)?;
        let mut command = Command::new("bash");
        command
            .current_dir(&item.root)
            .arg("scripts/container.sh")
            .arg("env")
            .arg("RUSTUP_AUTO_INSTALL=0")
            .arg(format!("RUSTUP_TOOLCHAIN={}", item.toolchain))
            .arg("SNAPSHOT=y");
        for (key, value) in &item.resources {
            if key == "HOSTFWD_PORT"
                && let Some(port) = lease.port()
            {
                command.arg(format!("HOSTFWD_PORT={port}"));
                continue;
            }
            command.arg(format!("{key}={value}"));
        }
        command
            .arg("python3")
            .arg("-B")
            .arg("scripts/full_run.py")
            .arg("--run")
            .arg(&invocation.arch)
            .arg(&plan.revision)
            .arg(&item.image)
            .env("CONTAINER_TEST_RESULTS_DIR", &out)
            .env_remove("TEST_RESUME_FROM");
        let status = run_supervised_with(command, None, |command| lease.spawn(command))?;
        let signal = signals::received();
        let summary = out.join("summary.json");
        if signal != 0 && !summary.try_exists()? {
            crate::campaign::publish(
                &summary,
                &json!({
                    "mode": spec.mode,
                    "complete": false,
                    "host_exit": status_code(status),
                    "host_signal": signal,
                    "errors": [format!("host interrupted by signal {signal}")],
                }),
            )?;
        }
        ensure!(
            identity(root, &spec.patches)? == initial,
            "source changed during launch ({status})"
        );
        if let Some(code) = interrupted() {
            return Ok(code);
        }
        if !status.success() {
            return Ok(status_code(status));
        }
    }
    Ok(0)
}

pub(crate) fn execute_probe(
    root: &Path,
    run: ProbeRun<'_>,
    options: &ProbeOptions,
    included: &[PathBuf],
    patches: &[PathBuf],
) -> Result<ExitCode> {
    let ProbeRun {
        arch,
        libc,
        parent_run_id,
        limits,
    } = run;
    ensure!(matches!(arch, "rv" | "la"), "invalid architecture: {arch}");
    ensure!(matches!(libc, "musl" | "glibc"), "invalid libc: {libc}");
    ensure!(
        options.source.is_file(),
        "missing probe: {}",
        options.source.display()
    );
    ensure!(
        options.cflags.iter().all(|flag| !flag.is_empty()),
        "probe cflags must be non-empty strings"
    );
    signals::reset();
    signals::install();
    let spec = RunSpec {
        mode: "probe".into(),
        invocations: vec![InvocationSpec {
            arch: arch.into(),
            libc: Some(libc.into()),
            cases: Vec::new(),
        }],
        inputs: included.to_vec(),
        patches: patches.to_vec(),
        timeout: None,
        profile: None,
        timing_exclusive: false,
    };
    let initial = identity(root, patches)?;
    let base = Path::new("/tmp/opencode");
    fs::create_dir_all(base)?;
    let mut selected = None;
    for _ in 0..16 {
        let id = uuid_hex()?;
        let candidate = base.join(format!("full-{arch}-{}", &id[..8]));
        if candidate.exists() {
            continue;
        }
        selected = Some(candidate);
        break;
    }
    let out = selected.context("cannot allocate probe evidence directory")?;
    let (work_root, mut inputs) = prepare_invocation(
        root,
        &spec,
        &spec.invocations[0],
        &out,
        parent_run_id,
        true,
        Some(options),
    )?;
    ensure!(
        identity(root, patches)? == initial,
        "source changed during preparation"
    );
    let image = container_image(&work_root)?;
    let image_id = container_id(&image).context("cannot identify container image")?;
    let toolchain = toolchain(&work_root)?;
    let mut resource = resources(None, None);
    if let Some((kind, _)) = limits {
        if kind == Builtin::Pipe && env::var_os("SMP").is_none() {
            resource.insert("SMP".into(), "2".into());
        }
        if arch == "la" && resource["HOSTFWD_PORT"].is_empty() {
            resource.insert(
                "HOSTFWD_PORT".into(),
                if kind == Builtin::Pipe {
                    "15542"
                } else {
                    "5555"
                }
                .into(),
            );
        }
    }
    let revision = inputs["revision"]
        .as_str()
        .context("missing revision")?
        .to_owned();
    let object = inputs.as_object_mut().context("invalid prepared inputs")?;
    object.insert("arch".into(), json!(arch));
    object.insert("container_id".into(), json!(image_id));
    object.insert("resources".into(), json!(resource));
    fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
    ensure!(
        inputs["source_conflict"] != json!(true),
        "cannot verify prepared source"
    );
    let memory = memory_bytes(&resource["MEM"])?;
    let port = match (arch, resource["HOSTFWD_PORT"].as_str()) {
        ("la", "") => PortRequest::Auto,
        ("la", value) => PortRequest::Fixed(value.parse().context("invalid HOSTFWD_PORT")?),
        _ => PortRequest::Disabled,
    };
    let lease = host_pool()?.try_acquire_vm(VmRequest::normal(memory, port))?;
    println!("Evidence: {}", out.display());
    let mut command = Command::new("bash");
    command
        .current_dir(&work_root)
        .arg("scripts/container.sh")
        .arg("env")
        .arg("RUSTUP_AUTO_INSTALL=0")
        .arg(format!("RUSTUP_TOOLCHAIN={toolchain}"))
        .arg("SNAPSHOT=y");
    for (key, value) in &resource {
        if key == "HOSTFWD_PORT"
            && let Some(port) = lease.port()
        {
            command.arg(format!("HOSTFWD_PORT={port}"));
            continue;
        }
        command.arg(format!("{key}={value}"));
    }
    command
        .arg("python3")
        .arg("-B")
        .arg("scripts/full_run.py")
        .arg("--run")
        .arg(arch)
        .arg(&revision)
        .arg(&image)
        .env("CONTAINER_TEST_RESULTS_DIR", &out)
        .env_remove("TEST_RESUME_FROM");
    let status = run_supervised_with(command, limits.map(|(_, end)| end), |command| {
        lease.spawn(command)
    })?;
    if let Some(code) = interrupted() {
        return Ok(ExitCode::from(code as u8));
    }
    ensure!(
        identity(root, patches)? == initial,
        "source changed during launch ({status})"
    );
    if !status.success() {
        return Ok(ExitCode::from(status_code(status) as u8));
    }
    if let Some((kind, _)) = limits {
        kind.verify(&out, arch, libc)
            .with_context(|| format!("probe failed: {}", out.display()))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn interrupted() -> Option<i32> {
    let signal = signals::received();
    (signal != 0).then(|| 128 + signal)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        path::{Path, PathBuf},
        process::{Child, Command, Output, Stdio},
        thread,
        time::{Duration, Instant},
    };

    use tempfile::{TempDir, tempdir};

    use super::*;

    const FAKE_CONTAINER: &str = r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --print-image ]]; then
    echo "starryos-dev:test"
    exit 0
fi
exec "$@"
"#;

    const FAKE_FULL_RUN: &str = r##"import json, os, signal, sys, time
from pathlib import Path

if len(sys.argv) == 3 and sys.argv[1] == "--plan":
    arch = sys.argv[2]
    if arch not in ("rv", "la"):
        raise SystemExit(2)
    plan = json.loads(os.environ.get(
        "FAKE_PLAN_JSON", '{"musl": ["m1", "m2"], "glibc": ["g1", "g2"]}'
    ))
    if os.environ.get("FAKE_MUTATE_IMAGE"):
        with open(Path("testdata", f"sdcard-{arch}.img"), "ab") as stream:
            stream.write(b"changed")
    if log := os.environ.get("FAKE_PLAN_LOG"):
        with open(log, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({
                "LTP_PROFILE": os.environ.get("LTP_PROFILE"),
                "argv": sys.argv,
            }) + "\n")
    print(json.dumps(plan), flush=True)
    raise SystemExit(0)

if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch, revision, container = sys.argv[2:]
    out = Path(os.environ.get("CONTAINER_TEST_RESULTS_DIR") or "/test-results")
    inputs = json.loads((out / "inputs.json").read_text())
    calls = os.environ.get("FAKE_CALL_LOG")
    if calls:
        with open(calls, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({
                "arch": arch,
                "run_id": inputs["run_id"],
                "cases": inputs.get("replay", {}).get("cases", []),
                "ltp_profile": os.environ.get("LTP_PROFILE"),
            }) + "\n")
    if os.environ.get("FAKE_LAUNCH_FAIL"):
        print("fake launch failure", file=sys.stderr)
        raise SystemExit(int(os.environ["FAKE_LAUNCH_FAIL"]))
    replay = inputs.get("replay")
    libcs = {replay["libc"]: replay["cases"]} if replay else inputs["planned_expected"]
    manifest = {
        "run_id": inputs["run_id"],
        "revision": revision,
        "source_tree": inputs["source_tree"],
        "arch": arch,
        "mode": "runner" if replay else "full",
        "expected": inputs["planned_expected"],
        "image_sha256": inputs["image_sha256"],
        "container_id": inputs["container_id"],
        "resources": inputs["resources"],
        "campaign_attempt": inputs.get("campaign_attempt"),
        "replay": replay,
        "profile": "contest" if os.environ.get("LTP_PROFILE") == "contest" else "full",
        "contest_manifest_sha256": None,
        "timing_exclusive": bool(inputs.get("timing_exclusive")),
        "environment": {
            "SNAPSHOT": "y",
            "LTP_PROFILE": os.environ.get("LTP_PROFILE"),
        },
        "source_verified": True,
        "source_conflict": False,
        "container": container,
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2))
    limit = int(os.environ.get("FAKE_CANCEL_AFTER", "0")) or int(
        os.environ.get("FAKE_STOP_AFTER", "0")
    )
    if os.environ.get("FAKE_CANCEL_AFTER"):
        def stop(signum, frame):
            cleanup = os.environ.get("FAKE_CLEANUP")
            if cleanup:
                Path(cleanup).write_text("cleaned")
            raise SystemExit(128 + signum)
        signal.signal(signal.SIGTERM, stop)
        signal.signal(signal.SIGINT, stop)
    lines = []
    stats = {}
    started = 0
    for libc in ("musl", "glibc"):
        if libc not in libcs:
            continue
        names = libcs[libc]
        lines.append(f'#### OS COMP TEST GROUP START ltp-{libc} ####')
        count = 0
        for name in names:
            if limit and started >= limit:
                break
            lines.append(f"RUN LTP CASE {name}")
            lines.append(f"FAIL LTP CASE {name} : 0")
            started += 1
            count += 1
        lines.append(f'#### OS COMP TEST GROUP END ltp-{libc} ####')
        stats[libc] = {
            "expected": len(names),
            "started": count,
            "statuses": count,
            "nonzero": 0,
            "timeouts": 0,
        }
    for libc, names in libcs.items():
        stats.setdefault(libc, {
            "expected": len(names),
            "started": 0,
            "statuses": 0,
            "nonzero": 0,
            "timeouts": 0,
        })
    (out / f"{arch}.log").write_text("\n".join(lines) + "\n")
    if os.environ.get("FAKE_CANCEL_AFTER"):
        ready = os.environ.get("FAKE_READY")
        if ready:
            Path(ready).write_text("ready")
        while True:
            time.sleep(0.1)
    complete = started == sum(len(names) for names in libcs.values())
    summary = {
        "mode": manifest["mode"],
        "complete": complete,
        "ltp": stats,
        "errors": [],
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2))
    raise SystemExit(0 if complete else 1)

raise SystemExit(2)
"##;

    struct Fixture {
        tmp: TempDir,
        repo: PathBuf,
        calls: PathBuf,
        path: String,
    }

    impl Fixture {
        fn new() -> Self {
            let tmp = tempdir().unwrap();
            let repo = tmp.path().join("repo");
            let bin = tmp.path().join("bin");
            let calls = tmp.path().join("calls.jsonl");
            fs::create_dir_all(repo.join("scripts")).unwrap();
            fs::create_dir_all(repo.join("testdata")).unwrap();
            fs::create_dir_all(&bin).unwrap();
            write_exec(repo.join("scripts/container.sh"), FAKE_CONTAINER);
            fs::write(repo.join("scripts/full_run.py"), FAKE_FULL_RUN).unwrap();
            fs::write(repo.join("scripts/fixture.txt"), "# placeholder\n").unwrap();
            fs::write(repo.join("probe.c"), "int main(void) { return 0; }\n").unwrap();
            fs::write(
                repo.join("rust-toolchain.toml"),
                "[toolchain]\nchannel = \"test\"\n",
            )
            .unwrap();
            fs::write(repo.join(".gitignore"), "*.img\n").unwrap();
            fs::write(repo.join("testdata/sdcard-rv.img"), b"fake rv image").unwrap();
            fs::write(repo.join("testdata/sdcard-la.img"), b"fake la image").unwrap();
            write_exec(
                bin.join("docker"),
                &format!("#!/usr/bin/env bash\necho 'sha256:{}'\n", "a".repeat(64)),
            );
            git_ok(&repo, &["init", "-q"]);
            git_ok(&repo, &["config", "user.email", "xtest@example.invalid"]);
            git_ok(&repo, &["config", "user.name", "xtest"]);
            git_ok(&repo, &["add", "."]);
            git_ok(&repo, &["commit", "-q", "-m", "fixture"]);
            let path = format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default());
            Self {
                tmp,
                repo,
                calls,
                path,
            }
        }

        fn spec(&self, mode: &str, arch: &str, libc: Option<&str>, cases: &[&str]) -> RunSpec {
            RunSpec {
                mode: mode.into(),
                invocations: vec![InvocationSpec {
                    arch: arch.into(),
                    libc: libc.map(str::to_owned),
                    cases: cases.iter().map(|name| (*name).into()).collect(),
                }],
                inputs: vec![],
                patches: vec![],
                timeout: None,
                profile: None,
                timing_exclusive: false,
            }
        }

        fn command(&self, spec: &RunSpec, stage: &Path, recover: Option<&Path>) -> Command {
            let mut command = Command::new(env::current_exe().unwrap());
            command
                .args(["--exact", "lifecycle::tests::helper_run", "--nocapture"])
                .current_dir(&self.repo)
                .env("LIFECYCLE_HELPER", "1")
                .env("HELPER_ROOT", &self.repo)
                .env("HELPER_STAGE", stage)
                .env("HELPER_SPEC", serde_json::to_string(spec).unwrap())
                .env("XTEST_PARENT_RUN_ID", "task-1")
                .env("PATH", &self.path)
                .env("FAKE_CALL_LOG", &self.calls)
                .env("FULL_TIMEOUT", "30")
                .env("MEM", "1G")
                .env("SMP", "1")
                .env_remove("HOSTFWD_PORT")
                .env_remove("TEST_RESUME_FROM")
                .env_remove("FAKE_STOP_AFTER")
                .env_remove("FAKE_CANCEL_AFTER")
                .env_remove("FAKE_LAUNCH_FAIL")
                .env_remove("FAKE_READY")
                .env_remove("FAKE_CLEANUP")
                .env_remove("FAKE_PLAN_JSON")
                .env_remove("FAKE_PLAN_LOG")
                .env_remove("FAKE_MUTATE_IMAGE")
                .env_remove("LTP_PROFILE")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(recover) = recover {
                command.env("HELPER_RECOVER", recover);
            } else {
                command.env_remove("HELPER_RECOVER");
            }
            command
        }

        fn run(&self, spec: &RunSpec, stage: &Path, recover: Option<&Path>) -> Output {
            self.command(spec, stage, recover).output().unwrap()
        }

        fn calls(&self) -> Vec<Value> {
            fs::read_to_string(&self.calls)
                .unwrap_or_default()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect()
        }
    }

    fn write_exec(path: PathBuf, content: &str) {
        fs::write(&path, content).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn git_ok(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(root)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    #[test]
    fn helper_prepare_scan() {
        let Ok(enabled) = env::var("LIFECYCLE_SCAN_HELPER") else {
            return;
        };
        assert_eq!(enabled, "1");
        let root = PathBuf::from(env::var("HELPER_ROOT").unwrap());
        let out = PathBuf::from(env::var("HELPER_OUT").unwrap());
        if let Err(error) = prepare_scan(&root, &out, &[]) {
            eprintln!("scan helper error: {error:#}");
            std::process::exit(98);
        }
    }

    #[test]
    fn snapshot_records_local_exclude_without_entering_source_tree_or_patch() {
        let fixture = Fixture::new();
        let exclude = git_path(&fixture.repo, "info/exclude").unwrap();
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(&exclude, b"local-ignored.txt\n").unwrap();
        fs::write(fixture.repo.join("local-ignored.txt"), b"ignored\n").unwrap();
        let out = fixture.tmp.path().join("snapshot-exclude");
        fs::create_dir(&out).unwrap();
        let (tree, patch) = snapshot(&fixture.repo, "HEAD", &[], &out).unwrap();
        assert_eq!(
            fs::read(out.join("git-exclude")).unwrap(),
            fs::read(&exclude).unwrap()
        );
        let source = save_source(&fixture.repo, &out, &tree, &patch).unwrap();
        assert_eq!(source["source_tree"].as_str(), Some(tree.as_str()));
        let tree_text = String::from_utf8(fs::read(out.join("source.ls-tree")).unwrap()).unwrap();
        assert!(!tree_text.contains("local-ignored.txt"));
        let patch_text = String::from_utf8_lossy(&patch);
        assert!(!patch_text.contains("local-ignored.txt"));
    }

    #[test]
    fn prepare_scan_records_local_exclude_for_linked_worktree() {
        let fixture = Fixture::new();
        let linked = fixture.tmp.path().join("linked");
        git_ok(
            &fixture.repo,
            &[
                "worktree",
                "add",
                "--detach",
                linked.to_str().unwrap(),
                "HEAD",
            ],
        );
        let exclude = fixture.repo.join(".git/info/exclude");
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(&exclude, b"scripts/__pycache__/\n").unwrap();
        fs::create_dir_all(linked.join("scripts/__pycache__")).unwrap();
        fs::write(linked.join("scripts/__pycache__/cache.pyc"), b"cache").unwrap();
        let out = fixture.tmp.path().join("scan-out");
        fs::create_dir(&out).unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "lifecycle::tests::helper_prepare_scan",
                "--nocapture",
            ])
            .current_dir(&linked)
            .env("LIFECYCLE_SCAN_HELPER", "1")
            .env("HELPER_ROOT", &linked)
            .env("HELPER_OUT", &out)
            .env("XTEST_PARENT_RUN_ID", "task-scan")
            .env("PATH", &fixture.path)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read(out.join("git-exclude")).unwrap(),
            fs::read(&exclude).unwrap()
        );
        let tree_text = String::from_utf8(fs::read(out.join("source.ls-tree")).unwrap()).unwrap();
        assert!(!tree_text.contains("__pycache__"));
        let patch_text = fs::read_to_string(out.join("combined.patch")).unwrap();
        assert!(!patch_text.contains("__pycache__"));
        let inputs: Value =
            serde_json::from_slice(&fs::read(out.join("inputs.json")).unwrap()).unwrap();
        assert_eq!(inputs["source_checks"]["prepared"], "verified");
    }

    #[test]
    fn helper_run() {
        let Ok(enabled) = env::var("LIFECYCLE_HELPER") else {
            return;
        };
        assert_eq!(enabled, "1");
        let spec: RunSpec = serde_json::from_str(&env::var("HELPER_SPEC").unwrap()).unwrap();
        let root = PathBuf::from(env::var("HELPER_ROOT").unwrap());
        let stage = PathBuf::from(env::var("HELPER_STAGE").unwrap());
        let recover = env::var_os("HELPER_RECOVER").map(PathBuf::from);
        match execute_in(
            &root,
            &spec,
            recover.as_deref(),
            env::var("XTEST_PARENT_RUN_ID").ok(),
            stage,
        ) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("helper error: {error:#}");
                std::process::exit(98);
            }
        }
    }

    #[test]
    fn patched_run_isolates_worktree_and_records_snapshot() {
        let fixture = Fixture::new();
        let patch = fixture.tmp.path().join("candidate.patch");
        let bytes = b"--- a/scripts/fixture.txt\n+++ b/scripts/fixture.txt\n@@ -1 +1 @@\n-# placeholder\n+# patched\n";
        fs::write(&patch, bytes).unwrap();
        let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
        spec.patches.push(patch);
        let stage = fixture.tmp.path().join("campaign-patch");
        let output = fixture.run(&spec, &stage, None);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let worktree = fixture.tmp.path().join("starryos-campaign-patch-0");
        assert_eq!(
            fs::read_to_string(worktree.join("scripts/fixture.txt")).unwrap(),
            "# patched\n"
        );
        assert!(worktree.join("testdata/sdcard-rv.img").is_file());
        let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
        assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
        let run = stage.join(&coverage.assignments[0].run_id);
        let inputs: Value =
            serde_json::from_slice(&fs::read(run.join("inputs.json")).unwrap()).unwrap();
        assert_eq!(inputs["worktree"], worktree.display().to_string());
        assert_eq!(inputs["patches"][0]["file"], "candidate-0.patch");
        assert_eq!(inputs["patches"][0]["sha256"], sha256_hex(bytes));
        assert_eq!(
            fs::read(run.join("candidate-0.patch")).unwrap(),
            bytes.to_vec()
        );
        assert!(
            String::from_utf8_lossy(&fs::read(run.join("combined.patch")).unwrap())
                .contains("+# patched")
        );
        assert_eq!(fixture.calls().len(), 1);
    }

    #[test]
    fn real_preparation_failure_leaves_no_campaign_or_launch() {
        let fixture = Fixture::new();
        let patch = fixture.tmp.path().join("bad.patch");
        fs::write(
            &patch,
            b"--- a/missing\n+++ b/missing\n@@ -1 +1 @@\n-a\n+b\n",
        )
        .unwrap();
        let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
        spec.patches.push(patch);
        let stage = fixture.tmp.path().join("campaign-stage");
        let output = fixture.run(&spec, &stage, None);
        assert_eq!(output.status.code(), Some(98));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("helper error"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!stage.join("campaign.json").exists());
        assert!(!stage.join("attempts").exists());
        assert!(fixture.calls().is_empty());
    }

    #[test]
    fn launch_failure_records_attempt_and_recovery_refuses_silent_retry() {
        let fixture = Fixture::new();
        let spec = fixture.spec("runner", "rv", Some("musl"), &["A", "B"]);
        let stage = fixture.tmp.path().join("campaign-launch-fail");
        let output = fixture
            .command(&spec, &stage, None)
            .env("FAKE_LAUNCH_FAIL", "3")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(fixture.calls().len(), 1);
        let campaign = Campaign::open(&stage).unwrap();
        let coverage = campaign.rebuild(&stage).unwrap();
        assert_eq!(coverage.assignments.len(), 1);
        assert!(
            coverage
                .conflicts
                .iter()
                .any(|line| line.contains("missing launch evidence")),
            "{:?}",
            coverage.conflicts
        );
        let recover_stage = fixture.tmp.path().join("campaign-recover");
        let recover = fixture.run(&spec, &recover_stage, Some(&stage));
        assert_eq!(recover.status.code(), Some(98));
        let stderr = String::from_utf8_lossy(&recover.stderr);
        assert!(stderr.contains("unsafe recovery"), "{stderr}");
        assert!(stderr.contains("missing launch evidence"), "{stderr}");
        assert_eq!(
            fixture.calls().len(),
            1,
            "started or uncertain run must not retry"
        );
    }

    #[test]
    fn cancellation_after_started_position_recovers_only_unstarted_suffix() {
        let fixture = Fixture::new();
        let spec = fixture.spec("runner", "rv", Some("musl"), &["A.32", "A.32", "B.64"]);
        let stage = fixture.tmp.path().join("campaign-cancel");
        let ready = fixture.tmp.path().join("ready");
        let cleanup = fixture.tmp.path().join("cleanup");
        let mut child: Child = fixture
            .command(&spec, &stage, None)
            .env("FAKE_CANCEL_AFTER", "1")
            .env("FAKE_READY", &ready)
            .env("FAKE_CLEANUP", &cleanup)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !ready.exists() && Instant::now() < deadline {
            assert!(
                child.try_wait().unwrap().is_none(),
                "helper exited before ready"
            );
            thread::sleep(Duration::from_millis(20));
        }
        assert!(ready.exists(), "fake run did not reach ready state");
        signals::send(child.id(), 15);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(143));
        assert!(cleanup.exists(), "cancellation did not reach launcher");
        assert_eq!(fixture.calls().len(), 1);

        let campaign = Campaign::open(&stage).unwrap();
        let before = campaign.rebuild(&stage).unwrap();
        assert!(before.conflicts.is_empty(), "{:?}", before.conflicts);
        assert_eq!(
            (before.assignments.len(), before.started, before.statuses),
            (1, 1, 1)
        );
        assert_eq!(before.positions[0].name, "A.32");
        assert!(before.positions[0].first.is_some());
        assert!(before.positions[1].first.is_none());
        assert!(before.positions[2].first.is_none());
        let run = crate::import::load(&stage.join(&before.assignments[0].run_id)).unwrap();
        assert_eq!(run.complete, Some(false));
        assert_eq!(run.summary["host_signal"], 15);
        assert_eq!(run.summary["host_exit"], 143);
        assert!(
            run.errors
                .iter()
                .any(|e| e == "host interrupted by signal 15")
        );
        let first_inputs: Value = serde_json::from_slice(
            &fs::read(
                stage
                    .join(&campaign.rebuild(&stage).unwrap().assignments[0].run_id)
                    .join("inputs.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(first_inputs["source_checks"]["prepared"], "verified");

        let recover_stage = fixture.tmp.path().join("campaign-cancel-recover");
        let output = fixture.run(&spec, &recover_stage, Some(&stage));
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let calls = fixture.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0]["cases"], json!(["A.32", "A.32", "B.64"]));
        assert_eq!(calls[1]["cases"], json!(["A.32", "B.64"]));
        assert_ne!(calls[0]["run_id"], calls[1]["run_id"]);

        let after = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
        assert!(after.conflicts.is_empty(), "{:?}", after.conflicts);
        assert_eq!(
            (after.assignments.len(), after.started, after.statuses),
            (2, 3, 3)
        );
        assert_eq!(after.assignments[1].ordinals["musl"], [2, 3]);
        assert_eq!(
            after.assignments[1].resume_from.as_deref(),
            Some(
                campaign.rebuild(&stage).unwrap().assignments[0]
                    .run_id
                    .as_str()
            )
        );
        assert_eq!(
            after.positions[0].first.as_ref().unwrap().run_id,
            calls[0]["run_id"].as_str().unwrap()
        );
        assert_eq!(
            after.positions[1].first.as_ref().unwrap().run_id,
            calls[1]["run_id"].as_str().unwrap()
        );
    }

    #[test]
    fn changed_prepared_image_stops_before_launch_or_attempt() {
        let fixture = Fixture::new();
        let spec = fixture.spec("full", "rv", None, &[]);
        let stage = fixture.tmp.path().join("campaign-image-change");
        let output = fixture
            .command(&spec, &stage, None)
            .env("FAKE_MUTATE_IMAGE", "1")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(98));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("prepared test image changed"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(fixture.calls().is_empty());
        let campaign = Campaign::open(&stage).unwrap();
        assert!(campaign.rebuild(&stage).unwrap().assignments.is_empty());
    }

    #[test]
    fn full_campaign_records_both_libcs_and_rejects_partial_recovery() {
        let fixture = Fixture::new();
        let spec = fixture.spec("full", "rv", None, &[]);
        let stage = fixture.tmp.path().join("campaign-full");
        let output = fixture.run(&spec, &stage, None);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let campaign = Campaign::open(&stage).unwrap();
        assert_eq!(campaign.plan.mode, "full");
        let coverage = campaign.rebuild(&stage).unwrap();
        assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
        assert_eq!((coverage.started, coverage.statuses), (4, 4));
        assert_eq!(
            coverage
                .positions
                .iter()
                .map(|position| (position.libc.as_str(), position.name.as_str()))
                .collect::<Vec<_>>(),
            [
                ("musl", "m1"),
                ("musl", "m2"),
                ("glibc", "g1"),
                ("glibc", "g2")
            ]
        );

        let partial = fixture.tmp.path().join("campaign-full-partial");
        let output = fixture
            .command(&spec, &partial, None)
            .env("FAKE_STOP_AFTER", "1")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(fixture.calls().len(), 2);
        let partial_campaign = Campaign::open(&partial).unwrap();
        let partial_coverage = partial_campaign.rebuild(&partial).unwrap();
        assert_eq!(
            (partial_coverage.started, partial_coverage.statuses),
            (1, 1)
        );
        let recover_stage = fixture.tmp.path().join("campaign-full-recover");
        let recovery = fixture.run(&spec, &recover_stage, Some(&partial));
        assert_eq!(recovery.status.code(), Some(98));
        assert!(
            String::from_utf8_lossy(&recovery.stderr).contains("cannot filter a full invocation"),
            "{}",
            String::from_utf8_lossy(&recovery.stderr)
        );
        assert_eq!(
            fixture.calls().len(),
            2,
            "partial full recovery must not relaunch"
        );
        assert_eq!(
            partial_campaign
                .rebuild(&partial)
                .unwrap()
                .assignments
                .len(),
            1
        );
    }

    #[test]
    fn run_spec_defaults_legacy_json_and_rejects_unknown_profile() {
        let legacy = r#"{
            "mode": "runner",
            "invocations": [{"arch": "rv", "libc": "musl", "cases": ["A"]}],
            "inputs": [],
            "patches": [],
            "timeout": null
        }"#;
        let spec: RunSpec = serde_json::from_str(legacy).unwrap();
        assert_eq!(spec.profile, None);
        assert!(!spec.timing_exclusive);
        let value = serde_json::to_value(&spec).unwrap();
        assert_eq!(value["profile"], json!(null));
        assert_eq!(value["timing_exclusive"], json!(false));

        let mut contest_json = value.clone();
        contest_json["profile"] = json!("contest");
        contest_json["timing_exclusive"] = json!(true);
        let contest: RunSpec = serde_json::from_value(contest_json).unwrap();
        assert_eq!(contest.profile.as_deref(), Some("contest"));
        assert!(contest.timing_exclusive);

        let mut invalid_json = value;
        invalid_json["profile"] = json!("quick");
        let error = serde_json::from_value::<RunSpec>(invalid_json).unwrap_err();
        assert!(error.to_string().contains("invalid LTP profile"));

        let mut invalid = spec;
        invalid.profile = Some("quick".into());
        let tmp = tempdir().unwrap();
        let error = execute_in(
            tmp.path(),
            &invalid,
            None,
            Some("task".into()),
            tmp.path().join("stage"),
        )
        .unwrap_err();
        assert!(error.to_string().contains("invalid LTP profile"));
    }

    fn assignment_inputs(stage: &Path) -> (Value, Value) {
        let campaign = Campaign::open(stage).unwrap();
        let coverage = campaign.rebuild(stage).unwrap();
        let run = stage.join(&coverage.assignments[0].run_id);
        let inputs: Value =
            serde_json::from_slice(&fs::read(run.join("inputs.json")).unwrap()).unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(run.join("manifest.json")).unwrap()).unwrap();
        (inputs, manifest)
    }

    #[test]
    fn expired_probe_deadline_prevents_launch() {
        let result = run_supervised_with(Command::new("true"), Some(Instant::now()), |_| {
            panic!("expired probe must not start")
        });
        assert!(result.unwrap_err().to_string().contains("probe timeout"));
    }

    #[test]
    fn running_probe_is_terminated_and_reported_at_deadline() {
        let deadline = Instant::now() + Duration::from_millis(50);
        let result = run_supervised_with(
            {
                let mut command = Command::new("sleep");
                command.arg("5");
                command
            },
            Some(deadline),
            Command::spawn,
        );
        assert!(Instant::now() < deadline + Duration::from_secs(1));
        assert!(result.unwrap_err().to_string().contains("probe timeout"));
    }

    #[test]
    fn probe_preparation_archives_source_guest_and_cflags() -> Result<()> {
        let fixture = Fixture::new();
        let spec = fixture.spec("probe", "rv", Some("musl"), &[]);
        let c_out = fixture.tmp.path().join("probe-c");
        let options = ProbeOptions {
            source: PathBuf::from("probe.c"),
            guest: false,
            cflags: vec!["-std=c11".into(), "-Werror".into()],
        };
        prepare_invocation(
            &fixture.repo,
            &spec,
            &spec.invocations[0],
            &c_out,
            Some("task-1"),
            true,
            Some(&options),
        )?;
        let inputs: Value = serde_json::from_slice(&fs::read(c_out.join("inputs.json"))?)?;
        let archived = &inputs["replay"]["probe"];
        assert_eq!(archived["file"], "probe.c");
        assert_eq!(archived["cflags"], json!(["-std=c11", "-Werror"]));
        assert_eq!(
            fs::read(c_out.join("probe.c"))?,
            fs::read(fixture.repo.join("probe.c"))?
        );
        assert_eq!(inputs["source_checks"]["prepared"], "verified");
        assert_eq!(inputs["image_sha256"].as_str().map(str::len), Some(64));

        let guest_out = fixture.tmp.path().join("probe-guest");
        let guest = ProbeOptions {
            source: PathBuf::from("probe.c"),
            guest: true,
            cflags: vec![],
        };
        prepare_invocation(
            &fixture.repo,
            &spec,
            &spec.invocations[0],
            &guest_out,
            Some("task-1"),
            true,
            Some(&guest),
        )?;
        let guest_inputs: Value =
            serde_json::from_slice(&fs::read(guest_out.join("inputs.json"))?)?;
        assert_eq!(guest_inputs["replay"], json!({"libc": "musl", "cases": []}));
        assert_eq!(
            guest_inputs["guest_sha256"],
            json!(sha256_hex(&fs::read(fixture.repo.join("probe.c"))?))
        );
        assert_eq!(
            fs::read(guest_out.join("guest.sh"))?,
            fs::read(fixture.repo.join("probe.c"))?
        );
        Ok(())
    }

    #[test]
    fn prepared_inputs_record_profile_and_timing_exclusive() {
        let fixture = Fixture::new();
        let mut spec = fixture.spec("full", "rv", None, &[]);
        spec.profile = Some("contest".into());
        spec.timing_exclusive = true;
        let out = fixture.tmp.path().join("prepared-inputs");
        let (_work_root, _) = prepare_invocation(
            &fixture.repo,
            &spec,
            &spec.invocations[0],
            &out,
            Some("task-1"),
            true,
            None,
        )
        .unwrap();
        let inputs: Value =
            serde_json::from_slice(&fs::read(out.join("inputs.json")).unwrap()).unwrap();
        assert_eq!(inputs["profile"], json!("contest"));
        assert_eq!(inputs["timing_exclusive"], json!(true));
    }

    #[test]
    fn profile_reaches_inputs_manifest_and_container_environment() {
        let fixture = Fixture::new();
        let plans = fixture.tmp.path().join("plans.jsonl");
        let mut spec = fixture.spec("full", "rv", None, &[]);
        spec.profile = Some("contest".into());
        let stage = fixture.tmp.path().join("campaign-profile");
        let output = fixture
            .command(&spec, &stage, None)
            .env("FAKE_PLAN_LOG", &plans)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let plan_log: Vec<Value> = fs::read_to_string(&plans)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(plan_log.len(), 1);
        assert_eq!(plan_log[0]["LTP_PROFILE"], json!("contest"));
        let calls = fixture.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["ltp_profile"], json!("contest"));
        let (inputs, manifest) = assignment_inputs(&stage);
        assert_eq!(inputs["profile"], json!("contest"));
        assert_eq!(inputs["timing_exclusive"], json!(false));
        assert_eq!(inputs["resources"]["LTP_PROFILE"], json!("contest"));
        assert_eq!(manifest["profile"], json!("contest"));
        assert_eq!(manifest["timing_exclusive"], json!(false));
        assert_eq!(manifest["resources"]["LTP_PROFILE"], json!("contest"));
        assert_eq!(manifest["environment"]["LTP_PROFILE"], json!("contest"));
    }

    #[test]
    fn default_profile_and_timing_keep_full_behavior_without_ltp_profile() {
        let fixture = Fixture::new();
        let plans = fixture.tmp.path().join("plans.jsonl");
        let spec = fixture.spec("full", "rv", None, &[]);
        let stage = fixture.tmp.path().join("campaign-default-profile");
        let output = fixture
            .command(&spec, &stage, None)
            .env("FAKE_PLAN_LOG", &plans)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let plan_log: Vec<Value> = fs::read_to_string(&plans)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(plan_log.len(), 1);
        assert_eq!(plan_log[0]["LTP_PROFILE"], json!(null));
        let calls = fixture.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["ltp_profile"], json!(null));
        let (inputs, manifest) = assignment_inputs(&stage);
        assert_eq!(inputs["profile"], json!(null));
        assert_eq!(inputs["timing_exclusive"], json!(false));
        assert!(
            !inputs["resources"]
                .as_object()
                .unwrap()
                .contains_key("LTP_PROFILE")
        );
        assert_eq!(manifest["profile"], json!("full"));
        assert_eq!(manifest["timing_exclusive"], json!(false));
        assert!(
            !manifest["resources"]
                .as_object()
                .unwrap()
                .contains_key("LTP_PROFILE")
        );
        assert_eq!(manifest["environment"]["LTP_PROFILE"], json!(null));
    }

    #[test]
    fn timing_exclusive_selects_exclusive_lease_while_default_remains_normal() {
        let fixture = Fixture::new();
        let pool = host_pool().unwrap();
        let normal = pool
            .try_acquire_vm(VmRequest::normal(1024, PortRequest::Disabled))
            .unwrap();

        let mut exclusive = fixture.spec("full", "rv", None, &[]);
        exclusive.timing_exclusive = true;
        let exclusive_stage = fixture.tmp.path().join("campaign-timing-exclusive");
        let output = fixture
            .command(&exclusive, &exclusive_stage, None)
            .env("MEM", "64M")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(98));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("normal VM tasks are active"), "{stderr}");
        assert!(fixture.calls().is_empty());

        let normal_spec = fixture.spec("full", "rv", None, &[]);
        let normal_stage = fixture.tmp.path().join("campaign-normal-lease");
        let output = fixture
            .command(&normal_spec, &normal_stage, None)
            .env("MEM", "64M")
            .output()
            .unwrap();
        drop(normal);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fixture.calls().len(), 1);
    }
}
