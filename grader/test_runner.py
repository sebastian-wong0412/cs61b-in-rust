"""Regression tests for private reports, answer preservation and result states."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import grade


class GradingContractTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        private = patch.object(grade, "PRIVATE", Path(temporary.name))
        private.start()
        self.addCleanup(private.stop)

    def test_prepare_preserves_work_and_marks_only_response_fields(self):
        path = grade.prepare_responses("quiz01")
        data = json.loads(path.read_text(encoding="utf8"))
        for key, _, expected in grade.questions("quiz01"):
            data[key]["response"] = expected
        original = json.dumps(data)
        path.write_text(original, encoding="utf8")
        grade.prepare_responses("quiz01")
        self.assertEqual(path.read_text(encoding="utf8"), original)
        report = grade.grade("quiz01")
        self.assertEqual(report["status"], "passed")
        self.assertEqual(report["passed"], report["total"])
        self.assertEqual(json.loads((grade.PRIVATE / "grades/quiz01.json").read_text()), report)

    def test_missing_wrong_and_malformed_responses(self):
        self.assertEqual(grade.grade("d06")["status"], "unanswered")
        path = grade.answer_file("d06")
        data = json.loads(path.read_text())
        first = next(iter(data))
        data[first]["response"] = "not an integer"
        path.write_text(json.dumps(data))
        self.assertEqual(grade.grade("d06")["status"], "needs_work")
        path.write_text("{")
        report = grade.grade("d06")
        self.assertEqual(report["status"], "error")
        self.assertEqual(report["total"], 0)

    def test_build_timeout_is_reported_without_pass_credit(self):
        with patch.object(grade, "compiled_tests", side_effect=subprocess.TimeoutExpired("cargo", 180)):
            report = grade.grade("hw01")
        self.assertEqual((report["status"], report["passed"], report["total"]), ("error", 0, 0))

    def test_all_units_have_unique_discoverable_checks(self):
        for unit in grade.SUITES:
            self.assertTrue((grade.GRADER / "checks" / (unit + ".rs")).is_file(), unit)
        for unit in grade.UNITS:
            prompts = grade.questions(unit)
            self.assertEqual(prompts, grade.questions(unit))
            self.assertEqual(len(prompts), len({key for key, _, _ in prompts}))
            self.assertGreaterEqual(len(prompts), 2)


if __name__ == "__main__":
    unittest.main()
