#!/usr/bin/env python3
# Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).

import argparse
import datetime
import os
import socket
import subprocess
import sys
import threading

parser = argparse.ArgumentParser()
parser.add_argument("arch")

args = parser.parse_args()
arch = args.arch

if arch == "riscv64":
    target = "run-rv"
    test_image = "testdata/sdcard-rv.img"
elif arch == "loongarch64":
    target = "run-la"
    test_image = "testdata/sdcard-la.img"
else:
    parser.error("arch must be riscv64 or loongarch64")

if not os.path.isfile(test_image):
    parser.error(f"missing {test_image}; prepare it with sh scripts/fetch-test-images.sh")

p = subprocess.Popen(
    [
        "make",
        "ARCH=" + arch,
        "ACCEL=n",
        "CI_TEST=y",
        target,
    ],
    stderr=subprocess.PIPE,
    text=True,
)

ready = threading.Event()


def worker():
    for line in p.stderr:
        print(line, file=sys.stderr, end="")
        if "QEMU waiting for connection" in line:
            ready.set()
    ready.set()


thread = threading.Thread(target=worker)
thread.daemon = True
thread.start()

try:
    if not ready.wait(timeout=300):
        raise Exception("QEMU did not start within 300 seconds")
    if p.poll() is not None:
        raise Exception("QEMU exited prematurely")

    PROMPT = "starry:~#"
    EXIT_MARKER = "Shell exited; the guest kernel is idle."

    s = socket.create_connection(("localhost", 4444), timeout=5)
    s.settimeout(1)
    buffer = ""
    sent = False
    start = datetime.datetime.now()

    while datetime.datetime.now() - start <= datetime.timedelta(seconds=60):
        try:
            b = s.recv(1024).decode("utf-8", errors="ignore")
        except socket.timeout:
            continue
        except ConnectionError as e:
            print(e)
            break
        if not b:
            break

        print(b, end="", flush=True)
        buffer += b

        if PROMPT in buffer and not sent:
            s.sendall(b"exit\r\n")
            sent = True

        if sent and EXIT_MARKER in buffer:
            break

    if PROMPT not in buffer or not sent:
        raise Exception("Did not reach BusyBox shell prompt within 60 seconds")
    if EXIT_MARKER not in buffer:
        raise Exception("BusyBox shell did not exit cleanly within 60 seconds")

    print()
    print("\x1b[32m✔ Boot into BusyBox shell\x1b[0m")
except Exception:
    print("\x1b[31m❌ Boot failed or timed out\x1b[0m")
    raise
finally:
    if "s" in locals():
        s.close()
    try:
        p.wait(1)
    except subprocess.TimeoutExpired:
        p.terminate()
        p.wait()
