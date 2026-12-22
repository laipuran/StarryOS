import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

import lmbench_report


def group(libc: str, body: str) -> str:
    return (
        f"#### OS COMP TEST GROUP START lmbench-{libc} ####\n"
        f"{body}\n"
        f"#### OS COMP TEST GROUP END lmbench-{libc} ####\n"
    )


class LmbenchReportTest(unittest.TestCase):
    def test_parse_metrics_and_context(self):
        body = "\n".join(
            [
                "Simple syscall: 1.25 microseconds",
                "Pipe latency: 70.5 microseconds",
                "Pipe bandwidth: 250.25 MB/sec",
                "File /var/tmp/XXX write bandwidth: 42000 KB/sec",
                '"size=32k ovr=11.13',
                "2 30.5",
                "4 31.25",
                "96 34.75",
            ]
        )
        records, errors = lmbench_report.parse_text(group("musl", body), Path("la.log"))
        self.assertEqual(errors, [])
        self.assertEqual(len(records), 1)
        record = records[0]
        self.assertTrue(record["complete"])
        self.assertEqual(record["arch"], "la")
        self.assertEqual(record["libc"], "musl")
        self.assertEqual(record["metrics"]["simple_syscall_us"], 1.25)
        self.assertEqual(record["metrics"]["pipe_latency_us"], 70.5)
        self.assertEqual(record["metrics"]["pipe_bandwidth_mb_s"], 250.25)
        self.assertEqual(record["metrics"]["file_write_kb_s"], 42000)
        self.assertEqual(record["metrics"]["ctx_ovr_us"], 11.13)
        self.assertEqual(record["metrics"]["ctx_2_us"], 30.5)
        self.assertEqual(record["metrics"]["ctx_96_us"], 34.75)

    def test_parse_multiple_groups_and_infer_arch(self):
        text = group("musl", "Pipe latency: 100 microseconds") + group(
            "glibc", "Pipe latency: 120 microseconds"
        )
        records, errors = lmbench_report.parse_text(text, Path("logs/rv.log"))
        self.assertEqual(errors, [])
        self.assertEqual([(r["arch"], r["libc"]) for r in records], [("rv", "musl"), ("rv", "glibc")])

    def test_reports_missing_end_and_panic(self):
        text = "#### OS COMP TEST GROUP START lmbench-musl ####\nPipe latency: 1 microseconds\npanicked at bad\n"
        records, errors = lmbench_report.parse_text(text, Path("la.log"))
        self.assertEqual(len(records), 1)
        self.assertFalse(records[0]["complete"])
        self.assertTrue(any("missing END" in error for error in errors))
        self.assertTrue(any("panic" in error for error in errors))

    def test_compare_uses_medians_and_ranges(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "base"
            target = root / "target"
            base.mkdir()
            target.mkdir()
            (base / "la-r1.log").write_text(group("musl", "Pipe latency: 100 microseconds"))
            (base / "la-r2.log").write_text(group("musl", "Pipe latency: 120 microseconds"))
            (target / "la-r1.log").write_text(group("musl", "Pipe latency: 50 microseconds"))
            (target / "la-r2.log").write_text(group("musl", "Pipe latency: 70 microseconds"))

            base_groups, base_errors, _ = lmbench_report.parse_paths([base])
            target_groups, target_errors, _ = lmbench_report.parse_paths([target])
            self.assertEqual(base_errors + target_errors, [])
            rows = lmbench_report.compare(base_groups, target_groups)
            self.assertEqual(len(rows), 1)
            row = rows[0]
            self.assertEqual((row["arch"], row["libc"], row["metric"]), ("la", "musl", "pipe_latency_us"))
            self.assertEqual(row["base"]["median"], 110)
            self.assertEqual((row["base"]["min"], row["base"]["max"], row["base"]["n"]), (100, 120, 2))
            self.assertEqual(row["target"]["median"], 60)
            self.assertEqual(row["delta_median"], -50)
            self.assertAlmostEqual(row["delta_percent"], -50 / 110 * 100)

    def test_cli_json_comparison_and_errors(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "base"
            target = root / "target"
            base.mkdir()
            target.mkdir()
            (base / "la.log").write_text(group("glibc", "Pipe bandwidth: 100 MB/sec"))
            (target / "la.log").write_text(group("glibc", "Pipe bandwidth: 200 MB/sec"))

            stdout = io.StringIO()
            stderr = io.StringIO()
            with redirect_stdout(stdout), redirect_stderr(stderr):
                rc = lmbench_report.main(["--base", str(base), "--target", str(target), "--json"])
            self.assertEqual(rc, 0)
            self.assertEqual(stderr.getvalue(), "")
            payload = json.loads(stdout.getvalue())
            self.assertEqual(payload["schema_version"], 1)
            self.assertEqual(payload["errors"], [])
            self.assertEqual(len(payload["comparison"]), 1)
            self.assertEqual(payload["comparison"][0]["delta_median"], 100)

            stdout = io.StringIO()
            stderr = io.StringIO()
            with redirect_stdout(stdout), redirect_stderr(stderr):
                rc = lmbench_report.main(["--base", str(base), "--target", str(target)])
            self.assertEqual(rc, 0)
            self.assertIn("la/glibc", stdout.getvalue())
            self.assertIn("pipe_bandwidth_mb_s", stdout.getvalue())

    def test_cli_rejects_missing_path_and_incomplete_groups(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            broken = root / "la.log"
            broken.write_text("#### OS COMP TEST GROUP START lmbench-musl ####\nPipe latency: 1 microseconds\n")
            stdout = io.StringIO()
            stderr = io.StringIO()
            with redirect_stdout(stdout), redirect_stderr(stderr):
                rc = lmbench_report.main([str(broken), "--json"])
            self.assertEqual(rc, 1)
            payload = json.loads(stdout.getvalue())
            self.assertTrue(payload["errors"])
            self.assertIn("missing END", stderr.getvalue())

            stdout = io.StringIO()
            stderr = io.StringIO()
            with redirect_stdout(stdout), redirect_stderr(stderr):
                rc = lmbench_report.main([str(root / "missing.log")])
            self.assertEqual(rc, 1)
            self.assertIn("missing path", stderr.getvalue())


if __name__ == "__main__":
    unittest.main()
