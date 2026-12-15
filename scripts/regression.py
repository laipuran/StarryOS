"""Prepare one host-side evidence directory and run the fixed development image."""

import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=["rv", "la"])
    args = parser.parse_args()
    os.chdir(ROOT)
    Path("/tmp/opencode").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=f"full-{args.arch}-", dir="/tmp/opencode"))
    print(f"Evidence: {out}", flush=True)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    with (out / "combined.patch").open("wb") as patch:
        subprocess.run(["git", "diff", "--binary", revision], stdout=patch, check=True)
    container = ["bash", "scripts/container.sh"]
    image = subprocess.check_output([*container, "--print-image"], text=True).strip()
    toolchain = re.search(r'^channel = "([^"]+)"', (ROOT / "rust-toolchain.toml").read_text(), re.M)[1]
    defaults = {"MEM": "1G", "SMP": "1", "FULL_TIMEOUT": "86400", "HOSTFWD_PORT": ""}
    os.environ["CONTAINER_TEST_RESULTS_DIR"] = str(out)
    os.execvp("bash", [*container, "env", "RUSTUP_AUTO_INSTALL=0", f"RUSTUP_TOOLCHAIN={toolchain}",
                       "SNAPSHOT=y", *(f"{k}={os.getenv(k, v)}" for k, v in defaults.items()),
                       "python3", "-B", "scripts/test-shards.py", "--full", args.arch, revision, image])


if __name__ == "__main__":
    main()
