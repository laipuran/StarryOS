"""Freeze a host probe and prepare its payload inside the development container."""

import hashlib
import json
import subprocess


DEFAULT_CFLAGS = ("-std=gnu11", "-O2", "-static", "-pthread")


def archive(source, out, cflags=None):
    if cflags is not None and (
        not isinstance(cflags, list)
        or not cflags
        or any(not isinstance(flag, str) or not flag for flag in cflags)
    ):
        raise ValueError("probe cflags must be a non-empty list of strings")
    data = source.read_bytes()
    name = "probe.c" if source.suffix == ".c" else "guest.sh"
    (out / name).write_bytes(data)
    result = {"source": str(source.resolve()), "file": name,
              "sha256": hashlib.sha256(data).hexdigest()}
    if cflags is not None:
        result["cflags"] = list(cflags)
    return result


def prepare_probe(out, arch, libc, probe):
    source = out / probe["file"]
    if hashlib.sha256(source.read_bytes()).hexdigest() != probe["sha256"]:
        raise ValueError("archived probe source changed")
    if source.name == "guest.sh":
        return []
    cflags = probe.get("cflags", list(DEFAULT_CFLAGS))
    if (
        not isinstance(cflags, list)
        or not cflags
        or any(not isinstance(flag, str) or not flag for flag in cflags)
    ):
        raise ValueError("probe cflags must be a non-empty list of strings")

    target = {"rv": "riscv64", "la": "loongarch64"}[arch]
    abi = {"musl": "musl", "glibc": "gnu"}[libc]
    compiler = f"{target}-linux-{abi}-gcc"
    binary = out / "probe"
    command = [compiler, *cflags, source.name, "-o", binary.name]
    build = {"arch": arch, "libc": libc, "command": command, "log": "compile.log"}
    try:
        build["version"] = subprocess.check_output([compiler, "--version"], text=True).strip()
        with (out / "compile.log").open("wb") as log:
            result = subprocess.run(command, cwd=out, stdout=log, stderr=subprocess.STDOUT)
        build["exit"] = result.returncode
        result.check_returncode()
        build["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
    except (OSError, subprocess.CalledProcessError) as exc:
        build["error"] = str(exc)
        raise
    finally:
        (out / "compile.json").write_text(json.dumps(build, indent=2) + "\n")

    (out / "guest.sh").write_text('exec /tmp/runner-disk/probe "$1"\n')
    return [binary]
