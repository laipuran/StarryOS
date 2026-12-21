use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};

use anyhow::Result;
use serde_json::Value;

#[test]
fn target_is_visible_before_shutdown_and_is_not_the_final_verdict() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let repo = temp.path().join("repo");
    let out = temp.path().join("out");
    for dir in ["scripts", "testdata", "runner"] {
        fs::create_dir_all(repo.join(dir))?;
    }
    fs::write(repo.join(".gitignore"), "target/\n")?;
    fs::write(repo.join("scripts/full_run.py"), "")?;
    fs::write(repo.join("runner/contest.txt"), "first\nlast\n")?;
    fs::write(repo.join("testdata/sdcard-rv.img"), b"rv")?;
    // The TERM handler cannot complete until the caller has received the live event.
    fs::write(
        repo.join("scripts/container.sh"),
        r#"
if [[ $1 == --print-image ]]; then echo test-image; exit; fi
trap 'read -r -t 3 ack <&3 && [[ $ack == ack ]] && touch "$ACKED"; exit 143' TERM
exec 3<>"$GATE"
cat <<'LOG'
#### OS COMP TEST GROUP START ltp-musl ####
LTP profile: contest (2 requested)
RUN LTP CASE first
first.c:1: TPASS: ok
FAIL LTP CASE first : 0
RUN LTP CASE last
last.c:1: TPASS: earlier assertion passed
TIMEOUT LTP CASE last: deadline observed
FAIL LTP CASE last : 137
LOG
sleep 8 &
wait
"#,
    )?;
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=xtest",
            "-c",
            "user.email=xtest@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&repo)
                .status()?
                .success()
        );
    }
    let gate = temp.path().join("gate");
    let acked = temp.path().join("acked");
    assert!(Command::new("mkfifo").arg(&gate).status()?.success());
    let command = |name: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtest"));
        cmd.current_dir(&repo)
            .env("GATE", &gate)
            .env("ACKED", &acked)
            .env("XTEST_RESOURCE_DIR", temp.path().join("resources"))
            .env("TEST_MIN_MEM_GIB", "0.01")
            .env("MEM", "1M")
            .args([
                "--json",
                "prefix",
                "rv",
                "--timeout",
                "5",
                "--stop-after",
                name,
                "--results-dir",
            ])
            .arg(&out);
        cmd
    };
    let missing = command("missing").output()?;
    assert_eq!(missing.status.code(), Some(1));
    assert!(!out.exists());
    let mut child = command("last")
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let stderr = BufReader::new(child.stderr.take().unwrap());
    let event = stderr
        .lines()
        .map_while(std::result::Result::ok)
        .find_map(|line| line.strip_prefix("XTEST_TARGET ").map(str::to_owned))
        .expect("target event before child exit");
    let target: Value = serde_json::from_str(&event)?;
    let dir = Path::new(target["evidence"].as_str().unwrap());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(dir.join("target.json"))?)?,
        target
    );
    assert_eq!(target["exit"], 137);
    assert_eq!(target["timeout"], true);
    assert!(!dir.join("status.json").exists());
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&gate)?
        .write_all(b"ack\n")?;
    let result = child.wait_with_output()?;
    assert!(acked.exists());
    assert_eq!(result.status.code(), Some(2));
    let status: Value = serde_json::from_slice(&result.stdout)?;
    assert_eq!(status["data"]["exit_class"], "test_failure");
    assert_eq!(status["data"]["target"], target);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(dir.join("status.json"))?)?,
        status["data"]
    );
    Ok(())
}
