#!/usr/bin/env python3
"""Container-side low-level shard operations invoked by `xtest scan/resume`."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
ARCHES = ("rv", "la")
LIBCS = ("musl", "glibc")
LTP_DIR = "/ltp/testcases/bin"
INTERNAL_RESULTS_DIR = Path("/test-results")

try:
    from run_evidence import image_files
except ImportError:  # imported as a package in unit tests
    from scripts.run_evidence import image_files


def image_listing(arch: str) -> dict[str, list[str]]:
    image = ROOT / "testdata" / f"sdcard-{arch}.img"
    if not image.is_file():
        raise RuntimeError(
            f"Missing test image: {image}. Prepare it with: sh scripts/fetch-test-images.sh {arch}"
        )
    listing: dict[str, list[str]] = {}
    for libc in LIBCS:
        listing[f"/{libc}"] = image_files(image, f"/{libc}")
        listing[f"/{libc}{LTP_DIR}"] = image_files(image, f"/{libc}{LTP_DIR}")
    return listing


def make_args(memory: str, cpus: str, target: str) -> list[str]:
    return [
        "make",
        "--no-print-directory",
        f"MEM={memory}",
        f"SMP={cpus}",
        "TEST_ONLY=",
        target,
    ]


def build_kernel(arch: str, memory: str, cpus: str, log_root: Path) -> Path:
    build_log = log_root / f"build-{arch}.log"
    with build_log.open("w", encoding="utf-8") as log:
        result = subprocess.run(
            make_args(memory, cpus, f"test-kernel-{arch}"),
            cwd=ROOT,
            stdout=log,
            stderr=subprocess.STDOUT,
            check=False,
        )
    if result.returncode != 0:
        raise RuntimeError(
            f"Kernel build failed for {arch} (exit {result.returncode}); "
            f"see {build_log}"
        )

    path_result = subprocess.run(
        make_args(memory, cpus, f"test-kernel-path-{arch}"),
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    kernel = Path(path_result.stdout.strip())
    if not kernel.is_file():
        raise RuntimeError(f"Built kernel not found: {kernel}")
    return kernel


def read_manifest(log_root: Path) -> dict:
    path = log_root / "manifest.json"
    manifest = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(manifest, dict) or not isinstance(manifest.get("builds"), dict):
        raise RuntimeError(f"Invalid shard manifest: {path}")
    return manifest


def build_kernels(
    arches: list[str],
    manifest: dict,
    log_root: Path,
    memory: str,
    cpus: str,
) -> dict[str, Path]:
    from full_run import QEMU
    from run_evidence import check_source, first_line, sha256, write_manifest

    builds = manifest.get("builds")
    if not isinstance(builds, dict):
        raise RuntimeError("Invalid shard manifest: builds must be an object")
    if builds:
        raise RuntimeError(
            "Refusing duplicate build; manifest already records builds: "
            + ", ".join(builds)
        )
    check_source(manifest, ROOT, log_root, "before_build")
    write_manifest(log_root, manifest)
    if manifest.get("source_conflict"):
        raise RuntimeError("Source conflict detected before build")

    kernels: dict[str, Path] = {}
    for arch in arches:
        print(f"Building reusable {arch} test kernel once...", flush=True)
        kernels[arch] = build_kernel(arch, memory, cpus, log_root)
        image = ROOT / "testdata" / f"sdcard-{arch}.img"
        manifest["builds"][arch] = {
            "command": make_args(memory, cpus, f"test-kernel-{arch}"),
            "elf": str(kernels[arch]),
            "elf_sha256": sha256(kernels[arch]),
            "image_sha256": sha256(image),
            "qemu_version": first_line(QEMU[arch], "--version"),
        }
        check_source(manifest, ROOT, log_root, f"after_build_{arch}")
        write_manifest(log_root, manifest)
        print(f"{arch} kernel: {kernels[arch]}", flush=True)
        if manifest.get("source_conflict"):
            raise RuntimeError(f"Source conflict detected after building {arch}")
    return kernels


def finish_manifest(log_root: Path) -> dict:
    from run_evidence import check_source, sha256, write_manifest

    manifest = read_manifest(log_root)
    check_source(manifest, ROOT, log_root, "end")
    conflicts: list[str] = []
    for arch, build in manifest["builds"].items():
        if not isinstance(build, dict) or not {
            "elf",
            "elf_sha256",
            "image_sha256",
        }.issubset(build):
            raise RuntimeError(f"Invalid build record for {arch}")
        image = ROOT / "testdata" / f"sdcard-{arch}.img"
        if (
            sha256(build["elf"]) != build["elf_sha256"]
            or sha256(image) != build["image_sha256"]
        ):
            conflicts.append(arch)
    manifest["artifact_conflicts"] = conflicts
    write_manifest(log_root, manifest)
    return manifest


def parse_internal_arches(arguments: list[str], option: str) -> list[str]:
    arches = arguments[1:]
    if len(arches) not in (1, 2):
        raise ValueError(f"{option} requires one or two architectures")
    if len(set(arches)) != len(arches):
        raise ValueError(f"Duplicate architecture in {option} arguments")
    for arch in arches:
        if arch not in ARCHES:
            raise ValueError(f"Architecture must be rv or la, got: {arch}")
    return arches


def build_from_manifest(arches: list[str], log_root: Path) -> None:
    manifest = read_manifest(log_root)
    memory = os.getenv("MEM", "1G")
    cpus = os.getenv("SMP", "1")
    build_kernels(arches, manifest, log_root, memory, cpus)


def finish_from_manifest(log_root: Path) -> int:
    manifest = finish_manifest(log_root)
    if manifest.get("source_conflict") or manifest["artifact_conflicts"]:
        return 2
    return 0


def main() -> int:
    arguments = sys.argv[1:]
    if not arguments or arguments[0] not in ("--listing", "--build", "--finish"):
        print(
            "Usage: test-shards.py --listing <rv|la>... | --build <rv|la>... | --finish",
            file=sys.stderr,
        )
        return 2
    try:
        if arguments[0] == "--finish":
            if len(arguments) != 1:
                raise ValueError("--finish takes no arguments")
            return finish_from_manifest(INTERNAL_RESULTS_DIR)
        arches = parse_internal_arches(arguments, arguments[0])
        if arguments[0] == "--listing":
            listing = {arch: image_listing(arch) for arch in arches}
            print(json.dumps(listing), flush=True)
            return 0
        build_from_manifest(arches, INTERNAL_RESULTS_DIR)
        return 0
    except (
        OSError,
        RuntimeError,
        ValueError,
        KeyError,
        subprocess.CalledProcessError,
    ) as error:
        print(error, file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
