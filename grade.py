"""Grade local Rust implementations or short written checkpoints."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Lock

from grader.drills import UNITS, questions
from study import ROOT, prepare_workspace

GRADER = ROOT / "grader"
PRIVATE = ROOT / ".study"
SUITES = json.loads((GRADER / "suites.json").read_text(encoding="utf8"))
IDS = sorted(set(SUITES) | set(UNITS))
REVISIONS = dict.fromkeys(("hw02", "quiz01", "quiz19", "quiz20", "d01", "d05", "d12", "d13", "p4b", "p5a"), 2)
CASE_SECONDS = 8
_report_lock = Lock()


def read_report(path):
    # Windows can deny a read while a grader thread replaces this file.
    with _report_lock:
        report = json.loads(path.read_text(encoding="utf8"))
    if isinstance(report, dict) and report.get("revision", 1) == REVISIONS.get(path.stem, 1):
        return report
    return None


def write_json(path, value):
    """Publish only complete reports, even when a run is interrupted."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf8", dir=path.parent, delete=False) as stream:
        temp = Path(stream.name)
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    try:
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def answer_file(unit):
    return PRIVATE / "responses" / (unit + ".json")


def prepare_responses(unit, update=False):
    path = answer_file(unit)
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("x", encoding="utf8") as out:
            json.dump({k: {"prompt": p, "response": None} for k,p,_ in questions(unit)}, out,
                      ensure_ascii=False, indent=2)
            out.write("\n")
    except FileExistsError:
        if update:
            data = json.loads(path.read_text(encoding="utf-8-sig"))
            if not isinstance(data, dict):
                raise ValueError("Expected a JSON object in " + str(path))
            missing = {k: {"prompt": p, "response": None} for k,p,_ in questions(unit) if k not in data}
            if missing:
                write_json(path, {**data, **missing})
    return path


def written(unit):
    path = prepare_responses(unit)
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    if not isinstance(data, dict):
        raise ValueError("Expected a JSON object in " + str(path))
    cases = []
    for name, prompt, expected in questions(unit):
        item = data.get(name)
        response = item.get("response") if isinstance(item, dict) else None
        status = ("unanswered" if response is None or response == "" else
                  "passed" if str(response).strip() == str(expected) else "failed")
        cases.append({"name": name, "status": status, "feedback": prompt if status != "passed" else ""})
    return cases


def invoke(args, cwd, timeout):
    return subprocess.run(args, cwd=cwd, capture_output=True, text=True, errors="replace",
                          encoding="utf8", timeout=timeout, stdin=subprocess.DEVNULL,
                          creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0)


def output_tests(binary, project, groups):
    cases = []
    for name, examples in groups.items():
        status, feedback = "passed", ""
        for args, expected in examples:
            try:
                run = invoke([binary, *args], project, CASE_SECONDS)
            except subprocess.TimeoutExpired:
                status, feedback = "timeout", "Output check timed out. Check that your loop stops."
                break
            actual = run.stdout.removesuffix("\n")
            if run.returncode or actual != expected:
                status = "failed"
                feedback = (run.stderr[-1500:] if run.returncode else
                            f"Input {args[1:]!r}\nExpected {expected!r}\nObserved {actual[:200]!r}")
                break
        cases.append({"name": name, "status": status, "feedback": feedback})
    return cases


def compiled_tests(unit):
    crate = SUITES[unit]["crate"]
    project = ROOT / "coursework" / ("labs" if crate == "labs" else "assignments/" + crate)
    # One independent harness per suite. A broken project cannot block another one.
    folder = PRIVATE / "harnesses" / unit
    folder.mkdir(parents=True, exist_ok=True)
    path_value = lambda p: json.dumps(os.path.relpath(p, folder).replace(os.sep, "/"))
    output_cases = SUITES[unit].get("output_cases")
    kind = "bin" if output_cases else "test"
    manifest = (
        f'[package]\nname = "judge-{unit}"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n'
        f'[workspace]\n[dependencies]\nstudent = {{ package = "cs61b-{crate}", path = {path_value(project)} }}\n'
        f'[[{kind}]]\nname = "contract"\npath = {path_value(GRADER / "checks" / (unit + ".rs"))}\n'
    )
    target = folder / "Cargo.toml"
    if not target.exists() or target.read_text(encoding="utf8") != manifest:
        target.write_text(manifest, encoding="utf8")
    build = ["build", "--bin", "contract"] if output_cases else ["test", "--test", "contract", "--no-run"]
    result = invoke(["cargo", *build, "--offline",
                     "--message-format=json", "--target-dir", str(PRIVATE / "build")], folder, 180)
    binary, diagnostics = None, []
    for line in result.stdout.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("reason") == "compiler-message" and event["message"]["level"] == "error":
            diagnostics.append(event["message"].get("rendered") or event["message"]["message"])
        if event.get("reason") == "compiler-artifact" and event["target"]["name"] == "contract" and event.get("executable"):
            binary = event["executable"]
    if result.returncode or not binary:
        raise ValueError("Build failed.\n" + ("\n".join(diagnostics) or result.stderr)[-5500:])
    if output_cases:
        return output_tests(binary, project, output_cases)
    listing = invoke([binary, "--list", "--format", "terse"], project, 10)
    if listing.returncode:
        raise ValueError("Could not list checks: " + listing.stderr)
    names = [s.removesuffix(": test") for s in listing.stdout.splitlines() if s.endswith(": test")]
    if not names:
        raise ValueError("No contract tests discovered.")
    cases = []
    for name in names:
        try:
            check = invoke([binary, "--exact", name, "--color", "never"], project, CASE_SECONDS)
            passed = check.returncode == 0
            cases.append({"name": name, "status": "passed" if passed else "failed",
                          "feedback": "" if passed else (check.stdout + check.stderr)[-2500:]})
        except subprocess.TimeoutExpired:
            cases.append({"name": name, "status": "timeout",
                          "feedback": f"Check exceeded {CASE_SECONDS}s. Inspect termination and operation costs."})
    return cases


def grade(unit):
    entry = {"unit": unit, "revision": REVISIONS.get(unit, 1), "checked_at": datetime.now(timezone.utc).isoformat(), "cases": [],
             "review": SUITES[unit]["review"] if unit in SUITES else
             "Review the full written task separately: reasoning, proofs, design choices and original code."}
    try:
        cases = compiled_tests(unit) if unit in SUITES else written(unit)
        entry.update(cases=cases, passed=sum(c["status"] == "passed" for c in cases), total=len(cases))
        entry["status"] = ("passed" if entry["passed"] == len(cases) else
                           "unanswered" if all(c["status"] == "unanswered" for c in cases) else "needs_work")
    except (OSError, ValueError, subprocess.TimeoutExpired) as err:
        entry.update(status="error", error=str(err), passed=0, total=0)
    with _report_lock:
        write_json(PRIVATE / "grades" / (unit + ".json"), entry)
    return entry


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("units", nargs="*", help="one or more IDs, all, or list")
    parser.add_argument("--prepare", action="store_true", help="create editable written response sheets")
    parser.add_argument("--json", action="store_true", help="print machine-readable grade reports")
    args = parser.parse_args()
    if not args.units or args.units == ["list"]:
        print("Rust contracts: " + ", ".join(SUITES))
        print("Written checkpoints: " + ", ".join(sorted(UNITS)))
        return 0
    units = IDS if args.units == ["all"] else list(dict.fromkeys(args.units))
    if args.prepare and args.units == ["all"]:
        units = sorted(UNITS)
    unknown = set(units) - (set(UNITS) if args.prepare else set(IDS))
    if unknown:
        parser.error("Unsupported unit(s): " + ", ".join(sorted(unknown)) + ". Run grade.py list.")
    if args.prepare:
        for unit in units:
            print(prepare_responses(unit, update=True))
        return 0
    prepare_workspace()
    reports = []
    for unit in units:
        report = grade(unit)
        reports.append(report)
        if not args.json:
            print(f"{unit}: {report['status']} ({report['passed']}/{report['total']} checks)", flush=True)
            if "error" in report:
                print(report["error"])
            for case in report["cases"]:
                print(f"  {case['status']:10s} {case['name']}")
                if case["feedback"]:
                    print("    " + case["feedback"].strip().replace("\n", "\n    "))
            if unit in UNITS:
                print("  Response sheet:", answer_file(unit))
            print("  Manual review:", report["review"], flush=True)
    if args.json:
        print(json.dumps(reports, ensure_ascii=False))
    return 2 if any(r["status"] == "error" for r in reports) else int(any(r["status"] != "passed" for r in reports))


if __name__ == "__main__":
    sys.exit(main())
