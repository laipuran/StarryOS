"""One build/test task per bind-mounted worktree, including nested workers."""

import fcntl
import os
from pathlib import Path
import secrets
import sys


ROOT = Path(__file__).resolve().parents[1]


def acquire(fd):
    # Serialize admission only. Each member holds its own shared lease on the
    # root inode, so cargo clean, Docker and close_fds cannot split the lock.
    def busy():
        try:
            detail = (ROOT / "target" / ".xtest-task-info").read_text()
        except OSError:
            detail = "another build/test task"
        sys.exit(f"Worktree busy: {detail} holds {ROOT}")
    token = os.environ.get("XTEST_TASK")
    gate = os.open(ROOT / "scripts", os.O_RDONLY)
    try:
        # Parallel workers may arrive together; independent callers fail fast.
        try:
            fcntl.flock(gate, fcntl.LOCK_EX | (0 if token else fcntl.LOCK_NB))
        except BlockingIOError:
            busy()
        owner = ROOT / "target" / ".xtest-task"
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            if not token:
                busy()
            try:
                if owner.read_text() != token:
                    busy()
            except FileNotFoundError:  # cargo clean may remove target mid-task.
                busy()
        else:
            # A leftover file or inherited environment never establishes ownership.
            token = secrets.token_hex(16)
            owner.parent.mkdir(exist_ok=True)
            owner.write_text(token)
            name = Path(sys.argv[1] if len(sys.argv) > 1 else sys.argv[0]).name
            (owner.parent / ".xtest-task-info").write_text(f"{name} pid={os.getpid()}")
        fcntl.flock(fd, fcntl.LOCK_SH)
        return token
    finally:
        os.close(gate)


def lock_task():
    fd = os.open(ROOT, os.O_RDONLY)
    os.environ["XTEST_TASK"] = acquire(fd)
    os.set_inheritable(fd, True)


if __name__ == "__main__":
    if len(sys.argv) == 1:
        print(acquire(9))
    else:
        lock_task()
        os.execvp(sys.argv[1], sys.argv[1:])
