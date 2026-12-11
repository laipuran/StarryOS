# Targeted user-space regressions

`udp_recv_contract.c` exercises UDP behavior through public socket syscalls. It
covers unbound nonblocking `read`/`recv`/`recvfrom`, cross-thread bind and
reconnect wakeups, and an unbound blocking `recv` interrupted by
`shutdown(SHUT_RD)`. It verifies the Linux `ENOTCONN` result, wakeup to EOF,
`POLLOUT` after a later bind, and later receipt of queued data. Additional cases
cover reconnect queues, ingress filtering under 300 foreign packets, independent
wrong-peer `poll`/`recv` checks, epoll `data.fd` and matching-peer delivery,
`MSG_PEEK`. Shutdown EOF address cases check `recvfrom` and `recvmsg` preserve a
caller sentinel while setting the returned address length to zero; zero-length
and zero-capacity `recvfrom`/`recvmsg` cases reset a sentinel before each call
and assert that the real source address is written.
The `reconnect preserves datagram queued from former peer` assertion is
intentional: a datagram already queued before reconnect remains readable. It
continues to be part of the public-syscall contract.
Before each blocking-read case, the test waits until
`/proc/self/task/<tid>/stat` reports the worker in state `S` or `D`.
The shutdown/bind regression records whether the blocked reader has returned
after shutdown and before bind, then binds and queues a datagram without an
added delay. It checks that the in-flight receive returns EOF and the later
datagram remains queued. This bounded, repeated guest stress does not prove
that a particular shutdown/bind scheduling interleaving or race occurred in
any given run. The separate Linux control pins the reader at lower priority
and observes it still pending before bind; it establishes a reference
behavior, not that the target kernel took the same schedule. Procfs state does
not identify the exact wait channel. The runner validates each expected
`PASS` marker and exactly one `END LTP CASE udp_recv_contract : 0`.
On failure, `EPOLL_DIAG` reports the event count/mask, returned and expected
`data.fd`, receive result/errno, payload match, and source ports.

The connected epoll case injects a wrong-source packet and then delays a
matching packet; it checks the registered `data.fd` and that the consumer
receives the matching peer. It does not prove the poll/register/poll re-arm
race: connected UDP drops the wrong packet at ingress, before it can make the
socket ready or cause the `NoEvent` re-registration path. The generic
`NoEvent` registration race remains unresolved, and the historical RV glibc
epoll failure remains unlocated; neither is explained or negated by later passes.
Run it inside the fixed Dev Container with `TEST_IMAGE_LA` (LA) or `TEST_IMAGE`
(RV) set to an existing test image; a public image or hard link is safe input:

```sh
TEST_IMAGE_LA=testdata/sdcard-la.img SNAPSHOT=y MEM=1G SMP=1 \
  HOSTFWD_PORT=15540 QEMU_ARGS= just udp-recv-contract la musl
TEST_IMAGE_LA=testdata/sdcard-la.img SNAPSHOT=y MEM=1G SMP=1 \
  HOSTFWD_PORT=15540 QEMU_ARGS= just udp-recv-contract la glibc
```

The runner copies the input to its own disposable image under a directory whose
name contains spaces, verifies that copy has a distinct inode, and runs
`debugfs` and QEMU only against the copy. It quotes absolute host paths passed
to `debugfs` and removes the private directory on exit. This remains safe when
the worktree's `testdata` entries are missing or hard-linked to the main
worktree.

The runner bounds the timed shell (default 180 seconds) and uses GNU `timeout`
to send TERM, then KILL after 5 seconds. It records each isolated process
group's leader PID, PGID, and start time, signals the group only while that
identity still matches, drains descendants before the supervisor exits, and
clears the PGID after `wait`. Image preparation (`stat`, copy, compile,
`chmod`, `debugfs`, and `cmp`) also runs in supervised private process groups.
`UDP_RECV_CONTRACT_TIMEOUT` and `UDP_RECV_CONTRACT_KILL_AFTER` shorten the
guest limits for the process-tree boundary regression:

```sh
just container env MEM=1G SMP=1 SNAPSHOT=y HOSTFWD_PORT=15540 QEMU_ARGS= \
  bash -c 'bash tests/test-udp-recv-runner-timeout.sh la musl "target/udp contract la 64m.img"'
```

The boundary check exercises a post-wait failure, a guest timeout after more
than 12 seconds of preparation, TERM during copy/compile/stat/debugfs/cmp,
and TERM to the runner while a fake QEMU descendant ignores TERM and retains
the output pipe. It verifies owned groups stop, exact work directories are
removed, a concurrent directory survives, and the 64 MiB source image SHA-256
is unchanged. Its pre-existing-empty-directory assertion checks this test
script's own refusal/cleanup path; it does not exercise the contract runner's
handling of a caller-supplied pre-existing path. The post-wait case does not
force actual numeric PGID reuse.
