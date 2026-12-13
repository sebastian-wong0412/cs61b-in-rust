import json
from pathlib import Path
import tempfile
from threading import Event, Thread
import time
import unittest
from urllib.error import HTTPError
from urllib.request import Request, urlopen
from unittest.mock import patch

import grade
from grader import web
from study import CourseServer, Handler


class GradingWebTests(unittest.TestCase):
    def setUp(self):
        tmp = self.enter_temp()
        private = patch.object(grade, "PRIVATE", Path(tmp))
        private.start()
        self.addCleanup(private.stop)
        desk = patch.object(web, "desk", web.GradingDesk())
        desk.start()
        self.addCleanup(desk.stop)
        server = CourseServer(("127.0.0.1", 0), Handler)
        self.serving = Thread(target=server.serve_forever, daemon=True)
        self.serving.start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.origin = f"http://127.0.0.1:{server.server_port}"

    def enter_temp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        return temp.name

    def call(self, path, body=None, origin=None):
        return self.request("/api/grading/" + path, body, origin)

    def request(self, path, body=None, origin=None):
        headers = {"Content-Type": "application/json", "Origin": origin or self.origin}
        req = Request(self.origin + path,
                      None if body is None else json.dumps(body).encode(), headers)
        with urlopen(req, timeout=5) as response:
            return json.load(response)

    def test_only_explicit_local_exit_stops_serving(self):
        for body, origin, code in [(None, None, 404), ({}, "http://example.invalid", 403),
                                   ({"unit": "hw01"}, None, 400)]:
            with self.subTest(body=body, origin=origin), self.assertRaises(HTTPError) as err:
                self.request("/api/exit", body, origin)
            self.assertEqual(err.exception.code, code)
        self.assertEqual(self.request("/api/exit", {}), {"closing": True})
        self.serving.join(timeout=2)
        self.assertFalse(self.serving.is_alive())
        with self.assertRaises(web.RequestError) as err:
            web.desk.submit("hw01", "run", {})
        self.assertEqual(err.exception.status, 409)

    def test_save_grade_and_reopen_written_work(self):
        state = self.call("quiz01")
        self.assertIsNone(state["report"])
        answers = {key: str(expected) for key, _, expected in grade.questions("quiz01")}
        body = {"revision": state["revision"], "answers": answers}
        saved = self.call("quiz01/save", body)
        self.assertNotEqual(saved["revision"], body["revision"])
        with self.assertRaises(HTTPError) as stale:
            self.call("quiz01/save", body)
        self.assertEqual(stale.exception.code, 409)
        body["revision"] = saved["revision"]
        self.call("quiz01/run", body)
        for _ in range(100):
            result = self.call("quiz01")
            if not result["running"]:
                break
            time.sleep(.01)
        self.assertEqual(result["report"]["status"], "passed")
        self.assertEqual({q["id"]: q["response"] for q in result["questions"]}, answers)

        self.assertEqual(self.request("/api/grades")["quiz01"]["status"], "passed")
        # Editing a saved answer makes the previous grade stale on both views.
        body["revision"] = result["revision"]
        body["answers"][next(iter(answers))] = "999"
        updated = self.call("quiz01/save", body)
        self.assertIsNone(updated["report"])
        self.assertNotIn("quiz01", self.request("/api/grades"))

    def test_revised_handout_keeps_old_private_responses(self):
        path = grade.answer_file("hw05")
        legacy = {"old": {"prompt": "Earlier question", "response": "17"}}
        grade.write_json(path, legacy)
        state = self.call("hw05")
        self.assertTrue(state["handout"])
        answers = {q["id"]: "" for q in state["questions"]}
        self.call("hw05/save", {"answers": answers, "revision": state["revision"]})
        self.assertEqual(json.loads(path.read_text(encoding="utf8"))["old"], legacy["old"])

    def test_milestone_is_separate_from_full_completion(self):
        cases = [{"name": "basic", "status": "passed", "feedback": ""}]
        with patch.object(grade, "compiled_tests", return_value=cases) as run:
            state = self.call("p2/run", {"milestone": True})
            for _ in range(100):
                if not state["running"]:
                    break
                time.sleep(.01)
                state = self.call("p2")
            run.assert_called_once_with("p2", True)
            self.assertEqual(state["milestone_report"]["status"], "passed")
            self.assertIsNone(state["report"])
            summary = self.request("/api/grades")["p2"]
            self.assertEqual(summary["week"], 3)
            self.assertEqual(summary["milestone"], state["milestone"]["title"])
            full = grade.grade("p2")
            grade.grade("p2", milestone=True)
            self.assertEqual(self.call("p2")["report"], full)
            summary = self.request("/api/grades")["p2"]
            self.assertNotIn("milestone", summary)
            self.assertEqual(summary["status"], "passed")

    def test_unit_allowlist_and_same_origin(self):
        for path, body, origin, code in [
            ("unknown/run", {}, None, 404),
            ("hw01/run", {}, "http://example.invalid", 403),
            ("hw01/run", {"args": "ignored"}, None, 400),
            ("hw01/save", {}, None, 400),
            ("hw01/run", {"milestone": True}, None, 400),
            ("p2/run", {"milestone": True, "args": []}, None, 400),
        ]:
            with self.subTest(path=path, origin=origin), self.assertRaises(HTTPError) as bad:
                self.call(path, body, origin)
            self.assertEqual(bad.exception.code, code)

    def test_pending_run_survives_navigation_and_cannot_run_twice(self):
        release = Event()
        with patch.object(grade, "grade", side_effect=lambda _, **kwargs: release.wait(5)) as runner:
            try:
                self.assertTrue(self.call("hw01/run", {})["running"])
                self.assertTrue(self.call("hw01")["running"])
                with self.assertRaises(HTTPError) as exiting:
                    self.request("/api/exit", {})
                self.assertEqual(exiting.exception.code, 409)
                with self.assertRaises(HTTPError) as busy:
                    self.call("hw02/run", {})
                self.assertEqual(busy.exception.code, 409)
            finally:
                release.set()
            self.assertEqual(runner.call_count, 1)
