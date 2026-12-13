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

    def test_prepare_revised_sheet_keeps_old_work_and_adds_current_fields(self):
        path = grade.answer_file("quiz01")
        legacy = {"slice-1": {"prompt": "old", "response": 5}}
        grade.write_json(path, legacy)
        grade.prepare_responses("quiz01", update=True)
        saved = json.loads(path.read_text())
        self.assertEqual(saved["slice-1"], legacy["slice-1"])
        for current, _, _ in grade.questions("quiz01"):
            self.assertIsNone(saved[current]["response"])

    def test_old_completion_only_counts_for_the_same_exercise(self):
        for unit in ("hw01", "hw02"):
            path = grade.PRIVATE / "grades" / (unit + ".json")
            old = {"unit": unit, "status": "passed"}
            grade.write_json(path, old)
            self.assertEqual(grade.read_report(path), old if unit == "hw01" else None)
        grade.write_json(path, {**old, "revision": grade.REVISIONS["hw02"]})
        self.assertEqual(grade.read_report(path)["status"], "passed")

    def test_output_contract_preserves_leading_spaces_and_detects_timeout(self):
        group = {"shape": [(["triangle", "2"], " *\n**")]}
        for output, expected in ((" *\n**\n", "passed"), ("*\n**\n", "failed")):
            with patch.object(grade, "invoke", return_value=subprocess.CompletedProcess([], 0, output, "")):
                self.assertEqual(grade.output_tests("driver", ".", group)[0]["status"], expected)
        with patch.object(grade, "invoke", side_effect=subprocess.TimeoutExpired("driver", 8)):
            self.assertEqual(grade.output_tests("driver", ".", group)[0]["status"], "timeout")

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

    def test_written_checks_accept_equivalent_integers_only(self):
        for unit in grade.UNITS:
            sheet = {k: {"response": f"{v:04d}"} for k, _, v in grade.questions(unit)}
            grade.write_json(grade.answer_file(unit), sheet)
            self.assertEqual(grade.grade(unit)["status"], "passed", unit)
            sheet[next(iter(sheet))]["response"] = "3.1"
            raw = json.dumps(sheet).encode()
            self.assertEqual(grade.written(unit, raw)[0]["status"], "failed")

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
