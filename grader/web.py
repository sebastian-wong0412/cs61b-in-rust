"""Local dashboard access to the same grader used by the CLI."""
import hashlib
import json
import re
from threading import Lock, Thread

import grade as engine


class RequestError(Exception):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


class GradingDesk:
    def __init__(self):
        self.lock = Lock()
        self.active = None
        self.errors = {}
        self.closing = False

    def begin_exit(self):
        with self.lock:
            if self.active is not None:
                raise RequestError(409, f"{self.active.upper()} is still grading. Exit after its result is saved.")
            self.closing = True

    @staticmethod
    def sheet(unit):
        path = engine.answer_file(unit)
        try:
            raw = path.read_bytes()
        except FileNotFoundError:
            raw = b""
        try:
            data = json.loads(raw.decode("utf-8-sig")) if raw else {}
            if not isinstance(data, dict):
                raise ValueError()
        except (ValueError, UnicodeError) as error:
            raise RequestError(422, f"Your saved sheet could not be read. Check {path.name} in .study/responses.") from error
        fields = []
        for key, prompt, _ in engine.questions(unit):
            item = data.get(key, {})
            if not isinstance(item, dict):
                raise RequestError(422, "The saved response sheet contains an invalid entry.")
            fields.append({"id": key, "prompt": prompt, "response": item.get("response")})
        return fields, hashlib.sha256(raw).hexdigest(), data

    def state(self, unit):
        with self.lock:
            fields, revision, _ = self.sheet(unit) if unit in engine.UNITS else (None, None, None)
            try:
                report = engine.read_report(engine.PRIVATE / "grades" / (unit + ".json"))
            except (FileNotFoundError, ValueError):
                report = None
            milestone = engine.SUITES.get(unit, {}).get("milestone")
            partial = None
            if milestone:
                try:
                    partial = engine.read_report(engine.PRIVATE / "milestones" / (unit + ".json"))
                except (FileNotFoundError, ValueError):
                    pass
            return {"unit": unit, "running": self.active == unit, "report": report,
                    "handout": unit in engine.HANDOUT_CHECKS,
                    "milestone": milestone, "milestone_report": partial,
                    "questions": fields, "revision": revision, "error": self.errors.get(unit)}

    def submit(self, unit, action, payload):
        if not isinstance(payload, dict) or action not in {"save", "run"}:
            raise RequestError(400, "Invalid grading request.")
        with self.lock:
            if self.closing:
                raise RequestError(409, "The course is closing. Reopen the dashboard to continue.")
            if self.active == unit or (action == "run" and self.active is not None):
                raise RequestError(409, f"{self.active.upper()} is running. Wait for it to finish.")
            milestone = action == "run" and payload.get("milestone") is True
            if milestone and (len(payload) != 1 or not engine.SUITES.get(unit, {}).get("milestone")):
                raise RequestError(400, "This unit has no matching milestone.")
            if unit in engine.UNITS:
                fields, revision, data = self.sheet(unit)
                if payload.get("revision") != revision:
                    raise RequestError(409, "Your saved answers changed. Reload the page to review the newer draft.")
                answers = payload.get("answers")
                if not isinstance(answers, dict) or set(answers) != {q["id"] for q in fields}:
                    raise RequestError(400, "Submit the answer fields shown on this page.")
                # Keep responses to retired prompts when saving an updated worksheet.
                for q in fields:
                    value = answers[q["id"]]
                    if not isinstance(value, str) or not re.fullmatch(r"-?[0-9]{1,32}|", value.strip()):
                        raise RequestError(400, "Enter a whole number or leave the field blank.")
                    data[q["id"]] = {"prompt": q["prompt"], "response": value.strip() or None}
                engine.write_json(engine.answer_file(unit), data)
            elif action == "save" or (payload and not milestone):
                raise RequestError(400, "Rust checks use the source files saved in your IDE.")
            if action == "run":
                self.errors.pop(unit, None)
                self.active = unit
                try:
                    Thread(target=self._run, args=(unit, milestone), daemon=True).start()
                except RuntimeError:
                    self.active = None
                    raise
        return self.state(unit)

    def _run(self, unit, milestone):
        try:
            engine.grade(unit, milestone=milestone)
        except Exception as error:
            with self.lock:
                self.errors[unit] = f"Could not finish grading: {error}"
        finally:
            with self.lock:
                self.active = None


desk = GradingDesk()
