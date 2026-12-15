import csv
import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from runpy import run_path


SCRIPT = Path(__file__).with_name("test-shards.py")
SPEC = importlib.util.spec_from_file_location("test_shards", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
test_shards = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = test_shards
SPEC.loader.exec_module(test_shards)
full_run = run_path(str(SCRIPT.with_name("full_run.py")))
coverage = full_run["coverage"]


class FullRunTest(unittest.TestCase):
    def test_panic_keeps_trace_then_stops_silent_guest(self):
        command = ["timeout", "-k", "1s", "8s", "sh", "-c",
                   "echo 'Launching: qemu-system-riscv64'; "
                   "echo 'panicked at library/alloc/src/alloc.rs:437:13:'; "
                   "echo 'Backtrace: TaskStack::alloc'; sleep 30"]
        with tempfile.TemporaryFile() as raw, tempfile.TemporaryFile(mode="w+") as timeline:
            status, launches = full_run["capture"](command, raw, timeline)
            self.assertEqual(len(launches), 1)
            self.assertNotIn(status, (0, 124))
            raw.seek(0)
            self.assertIn(b"Backtrace: TaskStack::alloc", raw.read())

    def test_panic_report_is_bounded(self):
        result = self.check_log([
            "RUN LTP CASE a", "panicked at src/main.rs:4:1:",
            "memory allocation of 262144 bytes failed", "Backtrace:",
            *(["panicked at another.rs:1:1:"] * 100),
        ])
        self.assertEqual(sum("panicked at" in e for e in result["errors"]), 1)
        self.assertEqual(result["last_ltp_case"], "musl:a")
        self.assertEqual(result["first_panic"], {
            "line": 3, "location": "panicked at src/main.rs:4:1:",
            "next_line": "memory allocation of 262144 bytes failed",
        })

    def check_log(self, cases, bench="Unixbench PIPE test(lps): 12"):
        lines = [
            "#### OS COMP TEST GROUP START ltp-musl ####",
            *cases,
            "#### OS COMP TEST GROUP END ltp-musl ####",
            "#### OS COMP TEST GROUP START unixbench-musl ####",
            bench,
            "#### OS COMP TEST GROUP END unixbench-musl ####",
        ]
        return coverage(lines, {"musl": ["a", "b"]}, {"musl": ["PIPE"]})

    def test_nonzero_and_timeout_have_real_statuses(self):
        result = self.check_log([
            "RUN LTP CASE a", "\x1b[mFAIL LTP CASE a : 2",
            "RUN LTP CASE b", "TIMEOUT LTP CASE b: deadline observed",
            "FAIL LTP CASE b : 143",
        ])
        self.assertEqual(result["errors"], [])
        self.assertEqual(result["ltp"]["musl"]["timeouts"], 1)
        self.assertEqual(result["ltp"]["musl"]["nonzero"], 2)

    def test_group_end_does_not_prove_coverage(self):
        a = ["RUN LTP CASE a", "FAIL LTP CASE a : 0"]
        b = ["RUN LTP CASE b", "FAIL LTP CASE b : 0"]
        for cases in (b + a, a + a, a + b[:1], a + a[1:] + b, a[:1] + b + a[1:],
                      a + b + ["LTP runner stopped; remaining cases and groups were not run."]):
            with self.subTest(cases=cases):
                self.assertTrue(self.check_log(cases)["errors"])
        self.assertTrue(self.check_log(a + b, bench="")["errors"])


class MemoryAdmissionTest(unittest.TestCase):
    def test_vm_slots_are_limited_by_available_memory_and_job_ceiling(self):
        gib = 1024**3

        self.assertEqual(
            test_shards.memory_admission_limit(8 * gib, 2 * gib, gib, 8), 6
        )
        self.assertEqual(
            test_shards.memory_admission_limit(5 * gib, 2 * gib, gib, 8), 3
        )
        self.assertEqual(
            test_shards.memory_admission_limit(2 * gib + gib // 2, 2 * gib, gib, 8),
            0,
        )
        self.assertEqual(
            test_shards.memory_admission_limit(16 * gib, 2 * gib, gib, 4), 4
        )

    def test_vm_memory_parser_supports_qemu_binary_suffixes(self):
        self.assertEqual(test_shards.memory_size_bytes("1G"), 1024**3)
        self.assertEqual(test_shards.memory_size_bytes("512M"), 512 * 1024**2)
        self.assertEqual(test_shards.memory_size_bytes("2GiB"), 2 * 1024**3)
        self.assertEqual(test_shards.memory_size_bytes("1024"), 1024)
        with self.assertRaises(ValueError):
            test_shards.memory_size_bytes("1G,maxmem=2G")


class ResumeTasksTest(unittest.TestCase):
    def test_case_markers_accept_new_and_legacy_end_lines(self):
        with tempfile.TemporaryDirectory() as directory:
            log_path = Path(directory) / "batch.log"
            log_path.write_text(
                "RUN LTP CASE legacy\n"
                "FAIL LTP CASE legacy : 0\n"
                "RUN LTP CASE current\n"
                "END LTP CASE current : 139\n",
                encoding="utf-8",
            )

            started, ended = test_shards.ltp_case_markers(log_path)

            self.assertEqual(started, {"legacy", "current"})
            self.assertEqual(ended, {"legacy", "current"})

    def test_timed_out_batch_splits_unstarted_suffix_into_single_case_tasks(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            selector = "ltp-batch:musl:first,stuck,later,last"
            log_path = root / "batch.log"
            log_path.write_text(
                "RUN LTP CASE first\n"
                "END LTP CASE first : 0\n"
                "RUN LTP CASE stuck\n",
                encoding="utf-8",
            )
            source = test_shards.Task("rv", selector, "rv-batch", log_path)

            tasks = test_shards.unstarted_ltp_tasks(source, root)

            self.assertEqual(
                [task.selector for task in tasks],
                ["ltp-batch:musl:later", "ltp-batch:musl:last"],
            )

    def test_timeout_before_first_case_preserves_failed_attempt(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            log = root / "boot.log"
            log.write_text("QEMU did not reach the LTP runner\n", encoding="utf-8")

            for cases in ("open10", "open10,openat01"):
                with self.subTest(cases=cases):
                    selector = f"ltp-batch:glibc:{cases}"
                    task = test_shards.Task("la", selector, "la-boot", log)
                    self.assertEqual(test_shards.unstarted_ltp_tasks(task, root), [])

    def test_resume_requeues_only_cases_not_started_in_timed_out_batch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            previous_dir = root / "previous"
            next_dir = root / "next"
            previous_dir.mkdir()
            next_dir.mkdir()
            batch_selector = "ltp-batch:musl:first,stuck,later,last"
            previous_log = previous_dir / "rv-ltp-musl-batch-0001.log"
            previous_log.write_text(
                "RUN LTP CASE first\n"
                "FAIL LTP CASE first : 0\n"
                "RUN LTP CASE stuck\n",
                encoding="utf-8",
            )
            results_path = previous_dir / "results.csv"
            with results_path.open("w", newline="", encoding="utf-8") as output:
                writer = csv.writer(output)
                writer.writerow(
                    [
                        "arch",
                        "selector",
                        "status",
                        "return_code",
                        "duration_s",
                        "log",
                    ]
                )
                writer.writerow(
                    [
                        "rv",
                        batch_selector,
                        "timeout",
                        -15,
                        "300.0",
                        str(previous_log),
                    ]
                )

            current_batch = test_shards.Task(
                "rv",
                batch_selector,
                "rv-ltp-musl-batch-0001",
                next_dir / "rv-ltp-musl-batch-0001.log",
            )
            tasks = test_shards.select_resume_tasks(
                {"rv": [current_batch]},
                ["rv"],
                results_path,
                next_dir,
            )

            self.assertEqual(
                [task.selector for task in tasks],
                ["ltp-batch:musl:later", "ltp-batch:musl:last"],
            )
            self.assertTrue(all(task.log_path.parent == next_dir for task in tasks))

    def test_resume_does_not_repeat_case_completed_by_recovery_singleton(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            previous = root / "previous"
            next_run = root / "next"
            previous.mkdir()
            next_run.mkdir()
            batch_selector = "ltp-batch:musl:first,second,third"
            batch_log = previous / "batch.log"
            batch_log.write_text(
                "RUN LTP CASE first\nEND LTP CASE first : 0\n",
                encoding="utf-8",
            )
            singleton_log = previous / "second.log"
            singleton_log.write_text(
                "RUN LTP CASE second\nEND LTP CASE second : 0\n",
                encoding="utf-8",
            )
            results_path = previous / "results.csv"
            with results_path.open("w", newline="", encoding="utf-8") as output:
                writer = csv.writer(output)
                writer.writerow(
                    [
                        "arch",
                        "selector",
                        "status",
                        "return_code",
                        "duration_s",
                        "log",
                    ]
                )
                writer.writerow(
                    ["rv", batch_selector, "timeout", "-15", "300.0", str(batch_log)]
                )
                writer.writerow(
                    [
                        "rv",
                        "ltp-batch:musl:second",
                        "finished",
                        "0",
                        "6.0",
                        str(singleton_log),
                    ]
                )

            current_batch = test_shards.Task(
                "rv",
                batch_selector,
                "rv-ltp-musl-batch-0001",
                next_run / "old-batch.log",
            )
            current_tasks = test_shards.select_resume_tasks(
                {"rv": [current_batch]},
                ["rv"],
                results_path,
                next_run,
            )

            self.assertEqual(
                [task.selector for task in current_tasks],
                ["ltp-batch:musl:third"],
            )

    def test_resume_keeps_never_started_batch_batched(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            previous = root / "previous"
            next_run = root / "next"
            previous.mkdir()
            next_run.mkdir()
            selector = "ltp-batch:glibc:case01,case02,case03"
            results_path = previous / "results.csv"
            with results_path.open("w", newline="", encoding="utf-8") as output:
                writer = csv.writer(output)
                writer.writerow(
                    [
                        "arch",
                        "selector",
                        "status",
                        "return_code",
                        "duration_s",
                        "log",
                    ]
                )
                writer.writerow(["rv", selector, "not_run_resource_guard", "", "0", ""])

            current = test_shards.Task(
                "rv", selector, "rv-ltp-glibc-batch-0001", next_run / "old.log"
            )
            tasks = test_shards.select_resume_tasks(
                {"rv": [current]},
                ["rv"],
                results_path,
                next_run,
            )

            self.assertEqual(len(tasks), 1)
            self.assertEqual(tasks[0].selector, selector)
            self.assertEqual(
                tasks[0].log_path, next_run / "rv-ltp-glibc-batch-0001.log"
            )

    def test_resume_skips_finished_scripts_and_retries_guarded_scripts(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            previous = root / "previous"
            next_run = root / "next"
            previous.mkdir()
            next_run.mkdir()
            results_path = previous / "results.csv"
            with results_path.open("w", newline="", encoding="utf-8") as output:
                writer = csv.writer(output)
                writer.writerow(
                    [
                        "arch",
                        "selector",
                        "status",
                        "return_code",
                        "duration_s",
                        "log",
                    ]
                )
                writer.writerow(
                    ["rv", "musl:basic_testcode.sh", "finished", "0", "10.0", ""]
                )
                writer.writerow(
                    ["rv", "glibc:basic_testcode.sh", "resource_guard", "", "5.0", ""]
                )

            current = [
                test_shards.Task(
                    "rv",
                    "musl:basic_testcode.sh",
                    "rv-musl-basic_testcode.sh",
                    next_run / "old-musl.log",
                ),
                test_shards.Task(
                    "rv",
                    "glibc:basic_testcode.sh",
                    "rv-glibc-basic_testcode.sh",
                    next_run / "old-glibc.log",
                ),
            ]
            tasks = test_shards.select_resume_tasks(
                {"rv": current},
                ["rv"],
                results_path,
                next_run,
            )

            self.assertEqual(
                [task.selector for task in tasks],
                ["glibc:basic_testcode.sh"],
            )


if __name__ == "__main__":
    unittest.main()
