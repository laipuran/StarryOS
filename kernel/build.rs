// LA musl 1.2.5: ../third_party/musl-1.2.5.tar.gz (MIT; see COPYRIGHT).
// musl-sched.patch from Buildroot 0437884e enables four Linux scheduler syscall wrappers.
use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() != "loongarch64" {
        return;
    }
    println!("cargo:rerun-if-changed=../scripts/build-musl.sh");
    println!("cargo:rerun-if-changed=../third_party/musl-1.2.5.tar.gz");
    println!("cargo:rerun-if-changed=../third_party/musl-sched.patch");
    let status = Command::new("sh")
        .arg("../scripts/build-musl.sh")
        .status()
        .expect("run musl build");
    assert!(status.success(), "LoongArch musl build failed: {status}");
}
