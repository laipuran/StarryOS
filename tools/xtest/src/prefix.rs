//! A deliberately partial contest run, never an importable full Campaign.
mod serial;
mod supervisor;

use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::Path,
    process::{Command, ExitCode},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    campaign::publish,
    contest,
    lifecycle::{self, signals},
    output::{self, ExitClass},
    resources::{PortRequest, VmRequest, host_pool, memory_bytes},
};

pub(crate) fn execute(
    root: &Path,
    arch: &str,
    libc: &str,
    target: &str,
    timeout: u32,
    results: &Path,
    json: bool,
) -> Result<ExitCode> {
    let manifest = fs::read_to_string(root.join(contest::LIST))?;
    let names = contest::manifest_names(&manifest)?;
    ensure!(names.contains(target), "not in {}: {target}", contest::LIST);
    let cases: Vec<_> = names.into_iter().collect();
    let mut tracker = serial::Tracker::new(arch, libc, &cases, target);
    let out =
        lifecycle::resolve_results_dir(results)?.join(format!("prefix-{}", lifecycle::uuid_hex()?));
    fs::create_dir(&out)?;
    eprintln!("证据目录：{}", out.display());
    signals::install();
    let mut observed = Value::Null;
    let result = (|| -> Result<()> {
        let memory = env::var("MEM").unwrap_or_else(|_| "1G".into());
        let smp = env::var("SMP").unwrap_or_else(|_| "1".into());
        let port = match (arch, env::var("HOSTFWD_PORT").unwrap_or_default().as_str()) {
            ("la", "") => PortRequest::Auto,
            ("la", port) => PortRequest::Fixed(port.parse().context("invalid HOSTFWD_PORT")?),
            _ => PortRequest::Disabled,
        };
        let request = VmRequest::timing_exclusive(memory_bytes(&memory)?, port);
        let lease = host_pool()?.try_acquire_vm(request)?;
        let mut command = Command::new("bash");
        command.current_dir(root).args([
            "scripts/container.sh",
            "env",
            "LTP_PROFILE=contest",
            "SNAPSHOT=y",
            &format!("MEM={memory}"),
            &format!("SMP={smp}"),
        ]);
        if let Some(port) = lease.port() {
            command.arg(format!("HOSTFWD_PORT={port}"));
        }
        command.args(["make", &format!("test-{arch}"), "TEST_ONLY="]);
        let source = lifecycle::identity(root, &[])?;
        let image = lifecycle::container_image(root)?;
        let disk = root.join(format!("testdata/sdcard-{arch}.img"));
        let disk_hash = lifecycle::file_hash(&disk).with_context(|| disk.display().to_string())?;
        publish(
            &out.join("inputs.json"),
            &json!({
                "arch": arch, "libc": libc, "stop_after": target, "timeout_seconds": timeout,
                "command": command.get_args().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>(),
                "source_identity": format!("{:x}", sha2::digest::Output::<Sha256>::from(source)),
                "image_sha256": format!("{:x}", sha2::digest::Output::<Sha256>::from(disk_hash)),
                "contest_manifest_sha256": format!("{:x}", Sha256::digest(&manifest)),
                "container": image, "timing_exclusive": true,
            }),
        )?;
        let mut timeline = File::create_new(out.join("timeline.log"))?;
        let started = Instant::now();
        supervisor::run(
            &mut command,
            &out.join("serial.log"),
            Duration::from_secs(timeout.into()),
            |cmd| lease.spawn(cmd),
            |line| {
                let elapsed = started.elapsed().as_secs_f64();
                writeln!(timeline, "{elapsed:.4} {line}")?;
                let Some(mut event) = tracker.line(line)? else {
                    return Ok(false);
                };
                event["elapsed_seconds"] = elapsed.into();
                event["evidence"] = json!(out);
                publish(&out.join("target.json"), &event)?;
                // Losing the SSH reader must not skip cleanup or invalidate saved evidence.
                let _ = writeln!(io::stderr().lock(), "XTEST_TARGET {event}");
                observed = event;
                Ok(true)
            },
        )?;
        ensure!(
            lifecycle::identity(root, &[])? == source,
            "source changed during prefix"
        );
        Ok(())
    })();
    let class = if signals::received() != 0 {
        ExitClass::Cancelled
    } else if result.is_err() || observed.is_null() {
        ExitClass::InfrastructureFailure
    } else if observed["passed"] == true {
        ExitClass::Success
    } else {
        ExitClass::TestFailure
    };
    let errors: Vec<_> = result
        .err()
        .map(|err| format!("{err:#}"))
        .into_iter()
        .collect();
    let data = json!({
        "mode": "prefix", "evidence": out, "target": observed, "errors": errors,
        "exit_class": class, "exit_code": class.run_exit_code(),
    });
    publish(&out.join("status.json"), &data)?;
    for message in errors {
        eprintln!("{message}");
    }
    if json {
        output::emit(&data)?;
    } else {
        println!(
            "[{arch} {libc}] {target}: {} · {}",
            class.as_str(),
            out.display()
        );
    }
    Ok(ExitCode::from(class.run_exit_code()))
}
