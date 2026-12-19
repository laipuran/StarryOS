use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, bail, ensure};
use tempfile::tempdir;
use xtest::resources::{
    MemorySource, PortRequest, ResourceConfig, ResourceError, ResourcePool, Unavailable, VmRequest,
};

const GIB: u64 = 1024 * 1024 * 1024;

struct FixedMemory(u64);

impl MemorySource for FixedMemory {
    fn available_bytes(&self) -> std::result::Result<u64, ResourceError> {
        Ok(self.0)
    }
}

fn pool(shared: &Path) -> ResourcePool {
    ResourcePool::open_with_memory(
        shared,
        ResourceConfig {
            min_mem_bytes: 2 * GIB,
            max_jobs: 1,
        },
        FixedMemory(4 * GIB),
    )
    .unwrap()
}

fn process_alive(pid: u32) -> bool {
    let Ok(text) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let Some((_, rest)) = text.rsplit_once(')') else {
        return false;
    };
    rest.split_whitespace()
        .next()
        .is_some_and(|state| state != "Z")
}

fn owned_by(pid: u32, marker: &Path) -> bool {
    fs::read(format!("/proc/{pid}/environ"))
        .ok()
        .is_some_and(|bytes| {
            bytes
                .split(|byte| *byte == 0)
                .any(|entry| entry.ends_with(marker.as_os_str().as_encoded_bytes()))
        })
}

fn kill_owned(pid: u32, marker: &Path) {
    if process_alive(pid) && owned_by(pid, marker) {
        let _ = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status();
    }
}

fn resource_fd_owners(shared: &Path) -> Result<Vec<String>> {
    let shared = shared.canonicalize()?;
    let mut owners = Vec::new();
    for entry in fs::read_dir("/proc")?.filter_map(Result::ok) {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(fds) = fs::read_dir(format!("/proc/{pid}/fd")) else {
            continue;
        };
        for fd in fds.filter_map(Result::ok) {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            if target.starts_with(&shared) {
                owners.push(format!(
                    "pid={pid} fd={} target={}",
                    fd.file_name().to_string_lossy(),
                    target.display()
                ));
            }
        }
    }
    Ok(owners)
}

const FAKE_DOCKER: &str = r#"#!/usr/bin/env bash
set -euo pipefail
state=${FAKE_DOCKER_STATE:?}
cmd=${1:-}
shift || true
case "$cmd" in
    run)
        name=
        quick=0
        while [[ $# -gt 0 ]]; do
            case "$1" in
                --name) name=$2; shift 2 ;;
                quick) quick=1; shift ;;
                *) shift ;;
            esac
        done
        echo "run $name $$" >> "$state/calls.log"
        echo "$$" > "$state/run-$name.pid"
        if (( quick )); then
            exec sleep 0.5
        fi
        exec sleep 300
        ;;
    stop)
        name=${!#}
        echo "stop-begin $name $$" >> "$state/calls.log"
        echo "$$" > "$state/stop-$$.pid"
        for _ in $(seq 1 100); do
            [[ -f "$state/allow-stop" ]] && break
            sleep 0.05
        done
        rm -f "$state/stop-$$.pid"
        pidfile="$state/run-$name.pid"
        if [[ -f "$pidfile" ]]; then
            pid=$(cat "$pidfile")
            kill "$pid" 2>/dev/null || true
            rm -f "$pidfile"
            echo "stop-done $name" >> "$state/calls.log"
            exit 0
        fi
        exit 1
        ;;
    rm)
        name=${!#}
        echo "rm $name" >> "$state/calls.log"
        pidfile="$state/run-$name.pid"
        if [[ -f "$pidfile" ]]; then
            pid=$(cat "$pidfile")
            kill -KILL "$pid" 2>/dev/null || true
            rm -f "$pidfile"
            exit 0
        fi
        exit 1
        ;;
    *)
        exit 0
        ;;
esac
"#;

#[test]
fn container_parent_exit_scheduler_helper() {
    let Ok(enabled) = env::var("XTEST_CONTAINER_PARENT_EXIT_HELPER") else {
        return;
    };
    assert_eq!(enabled, "1");
    let shared = PathBuf::from(env::var("HELPER_SHARED").unwrap());
    let repo = PathBuf::from(env::var("HELPER_REPO").unwrap());
    let state = PathBuf::from(env::var("HELPER_STATE").unwrap());
    let fake_bin = PathBuf::from(env::var("HELPER_FAKE_BIN").unwrap());
    let pid_file = PathBuf::from(env::var("HELPER_CONTAINER_PID_FILE").unwrap());
    let lease = pool(&shared)
        .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Disabled))
        .expect("scheduler helper must acquire the VM lease");
    let path = format!(
        "{}:{}",
        fake_bin.display(),
        env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new("bash");
    command
        .current_dir(&repo)
        .arg("scripts/container.sh")
        .arg("hold")
        .env("PATH", path)
        .env("FAKE_DOCKER_STATE", &state)
        .env_remove("XTEST_TASK")
        .env_remove("CONTAINER_TEST_RESULTS_DIR")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = lease
        .spawn(&mut command)
        .expect("scheduler helper must launch container.sh");
    fs::write(&pid_file, child.id().to_string()).unwrap();
    println!("READY");
    io::stdout().flush().unwrap();
    child.wait().unwrap();
}

struct Fixture {
    helper: Option<Child>,
    repo: PathBuf,
    state: PathBuf,
    fake_bin: PathBuf,
    pid_file: PathBuf,
    container_pid: Option<u32>,
    run_pid: Option<u32>,
}

impl Fixture {
    fn new(root: &Path) -> Result<Self> {
        let repo = root.join("repo");
        let state = root.join("state");
        let fake_bin = root.join("bin");
        fs::create_dir_all(repo.join("scripts"))?;
        fs::create_dir_all(&state)?;
        fs::create_dir_all(&fake_bin)?;
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/container.sh");
        let container = repo.join("scripts/container.sh");
        fs::copy(source, &container)?;
        fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
        let docker = fake_bin.join("docker");
        fs::write(&docker, FAKE_DOCKER)?;
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))?;
        Ok(Self {
            helper: None,
            repo,
            state,
            fake_bin,
            pid_file: root.join("container.pid"),
            container_pid: None,
            run_pid: None,
        })
    }

    fn container_command(&self) -> Command {
        let path = format!(
            "{}:{}",
            self.fake_bin.display(),
            env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new("bash");
        command
            .current_dir(&self.repo)
            .arg("scripts/container.sh")
            .arg("hold")
            .env("PATH", path)
            .env("FAKE_DOCKER_STATE", &self.state)
            .env_remove("XTEST_TASK")
            .env_remove("CONTAINER_TEST_RESULTS_DIR")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    fn spawn_scheduler(&mut self, shared: &Path) -> Result<()> {
        let child = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "container_parent_exit_scheduler_helper",
                "--nocapture",
            ])
            .env("XTEST_CONTAINER_PARENT_EXIT_HELPER", "1")
            .env("HELPER_SHARED", shared)
            .env("HELPER_REPO", &self.repo)
            .env("HELPER_STATE", &self.state)
            .env("HELPER_FAKE_BIN", &self.fake_bin)
            .env("HELPER_CONTAINER_PID_FILE", &self.pid_file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()?;
        self.helper = Some(child);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let run_pid = fs::read_dir(&self.state).ok().and_then(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .find(|path| {
                        path.file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(|name| name.starts_with("run-") && name.ends_with(".pid"))
                    })
                    .and_then(|path| fs::read_to_string(path).ok())
                    .and_then(|text| text.trim().parse::<u32>().ok())
            });
            let container_pid = fs::read_to_string(&self.pid_file)
                .ok()
                .and_then(|text| text.trim().parse::<u32>().ok());
            if let (Some(run_pid), Some(container_pid)) = (run_pid, container_pid) {
                self.run_pid = Some(run_pid);
                self.container_pid = Some(container_pid);
                return Ok(());
            }
            if let Some(status) = self.helper.as_mut().unwrap().try_wait()? {
                self.helper = None;
                bail!("scheduler helper exited before launching container: {status}");
            }
            ensure!(
                Instant::now() < deadline,
                "timed out waiting for fake container to start"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::write(self.state.join("allow-stop"), "1");
        if let Some(mut helper) = self.helper.take() {
            let _ = helper.kill();
            let _ = helper.wait();
        }
        if let Some(pid) = self.container_pid {
            kill_owned(pid, &self.state);
        }
        if let Some(pid) = self.run_pid {
            kill_owned(pid, &self.state);
        }
        if let Ok(entries) = fs::read_dir(&self.state) {
            for entry in entries.filter_map(Result::ok) {
                if let Some(pid) = fs::read_to_string(entry.path())
                    .ok()
                    .and_then(|text| text.trim().parse::<u32>().ok())
                {
                    kill_owned(pid, &self.state);
                }
            }
        }
    }
}

#[test]
fn scheduler_kill_keeps_lease_until_container_stops() -> Result<()> {
    let temp = tempdir()?;
    let mut fixture = Fixture::new(temp.path())?;
    let shared = temp.path().join("shared");
    fixture.spawn_scheduler(&shared)?;
    let run_pid = fixture.run_pid.unwrap();
    let container_pid = fixture.container_pid.unwrap();
    ensure!(process_alive(run_pid), "fake VM is not running");
    ensure!(process_alive(container_pid), "container.sh is not running");

    let shared_pool = pool(&shared);
    let request = VmRequest::normal(GIB, PortRequest::Disabled);
    let busy = shared_pool
        .try_acquire_vm(request.clone())
        .expect_err("scheduler lease must be visible to other worktrees");
    ensure!(
        matches!(
            busy,
            ResourceError::Unavailable(Unavailable::JobLimit {
                active: 1,
                max_jobs: 1
            })
        ),
        "unexpected contention result: {busy}"
    );

    let helper = fixture.helper.as_mut().unwrap();
    helper.kill()?;
    let status = helper.wait()?;
    fixture.helper = None;
    ensure!(!status.success(), "scheduler helper should die by SIGKILL");
    let busy = shared_pool
        .try_acquire_vm(request.clone())
        .expect_err("lease must remain held after scheduler exit while the VM is alive");
    ensure!(
        matches!(
            busy,
            ResourceError::Unavailable(Unavailable::JobLimit {
                active: 1,
                max_jobs: 1
            })
        ),
        "unexpected contention result before stop: {busy}"
    );

    let calls_path = fixture.state.join("calls.log");
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        let calls = fs::read_to_string(&calls_path).unwrap_or_default();
        if calls.lines().any(|line| line.starts_with("stop-begin ")) {
            break;
        }
        if Instant::now() >= deadline {
            bail!("container.sh never started stopping the container: calls={calls:?}");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let calls = fs::read_to_string(&calls_path)?;
    ensure!(
        !calls.contains("stop-done"),
        "fake docker stopped before the test allowed it: {calls:?}"
    );
    ensure!(
        process_alive(run_pid),
        "fake VM exited before stop completed"
    );
    ensure!(
        process_alive(container_pid),
        "container.sh exited before stop completed"
    );
    let busy = shared_pool
        .try_acquire_vm(request.clone())
        .expect_err("lease must remain held while the container is still stopping");
    ensure!(
        matches!(
            busy,
            ResourceError::Unavailable(Unavailable::JobLimit {
                active: 1,
                max_jobs: 1
            })
        ),
        "unexpected contention result during stop: {busy}"
    );

    fs::write(fixture.state.join("allow-stop"), "1")?;
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        let calls = fs::read_to_string(&calls_path).unwrap_or_default();
        if calls.contains("stop-done") && !process_alive(container_pid) && !process_alive(run_pid) {
            break;
        }
        if Instant::now() >= deadline {
            bail!(
                "container did not stop: container_alive={}, vm_alive={}, calls={calls:?}",
                process_alive(container_pid),
                process_alive(run_pid)
            );
        }
        thread::sleep(Duration::from_millis(20));
    }
    let lease = shared_pool
        .try_acquire_vm(request)
        .expect("container stop should release its inherited VM lease");
    drop(lease);
    Ok(())
}

#[test]
fn explicit_parent_pid_rejects_dead_parent_before_starting_container() -> Result<()> {
    let temp = tempdir()?;
    let fixture = Fixture::new(temp.path())?;
    let mut command = fixture.container_command();
    command
        .arg("quick")
        .env("XTEST_CONTAINER_PARENT_PID", "999999999");
    let status = command.status()?;
    ensure!(
        status.code() == Some(143),
        "container.sh should exit 143 before launching docker: {status}"
    );
    ensure!(
        !fixture.state.join("calls.log").exists(),
        "docker was invoked after the original parent already exited"
    );
    Ok(())
}

#[test]
fn normal_container_exit_leaves_no_watchdog_or_sleep_lease() -> Result<()> {
    let temp = tempdir()?;
    let fixture = Fixture::new(temp.path())?;
    let shared = temp.path().join("shared");
    let shared_pool = pool(&shared);
    let request = VmRequest::normal(GIB, PortRequest::Disabled);
    let lease = shared_pool.try_acquire_vm(request.clone())?;
    let mut command = fixture.container_command();
    command.arg("quick");
    let mut child = lease
        .spawn(&mut command)
        .expect("VM lease must spawn container.sh");
    let status = child.wait()?;
    ensure!(status.success(), "container.sh failed normally: {status}");
    drop(lease);
    let owners = resource_fd_owners(&shared)?;
    ensure!(
        owners.is_empty(),
        "normal container exit left inherited lease descriptors open: {owners:?}"
    );
    let reacquired = shared_pool
        .try_acquire_vm(request)
        .expect("normal container exit should release the VM lease");
    drop(reacquired);
    Ok(())
}
