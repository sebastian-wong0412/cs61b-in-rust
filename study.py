"""Serve the local course dashboard using only Python's standard library."""
import argparse
import json
import mimetypes
import os
from pathlib import Path
import re
import shutil
import tempfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote, urlsplit
from urllib.error import URLError
from urllib.request import urlopen
import webbrowser

ROOT = Path(__file__).resolve().parent
DASHBOARD = ROOT / "dashboard"
COURSEWORK = ROOT / "coursework"
READABLE = {".md", ".rs", ".toml", ".txt", ".csv", ".tsv", ".json", ".html", ".js", ".css", ".svg"}
BLOCKED = {"target", "saves", "__pycache__"}


def prepare_workspace():
    """Install a complete starter once. Preserve existing work on every launch."""
    starter = ROOT / "starter"
    if not COURSEWORK.exists():
        # Stage on the same volume so a failed first run never exposes a partial tree.
        with tempfile.TemporaryDirectory(prefix=".course-init-", dir=ROOT) as tmp:
            staged = Path(tmp) / "coursework"
            shutil.copytree(starter / "coursework", staged)
            try:
                staged.rename(COURSEWORK)
            except OSError:
                if not COURSEWORK.is_dir():
                    raise
    if not COURSEWORK.is_dir():
        raise OSError(f"Expected a coursework directory at {COURSEWORK}")
    for name in ("Cargo.toml", "Cargo.lock"):
        target = ROOT / name
        if not target.exists():
            data = (starter / name).read_bytes()
            try:
                with target.open("xb") as output:
                    output.write(data)
            except FileExistsError:
                pass


def course_file(name):
    """Resolve only published course assets, even if a URL contains dot segments."""
    path = (ROOT / name).resolve()
    if not path.is_relative_to(COURSEWORK) or path.suffix.lower() not in READABLE:
        return None
    if any(p.startswith(".") or p in BLOCKED for p in path.relative_to(COURSEWORK).parts):
        return None
    return path if path.is_file() else None


class Handler(BaseHTTPRequestHandler):
    def send_body(self, content, kind, status=200):
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(content)))
        self.send_header("Cache-Control", "no-store" if self.path.startswith("/api/") else "no-cache")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("X-Frame-Options", "DENY")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(content)

    def do_HEAD(self):
        self.do_GET()

    def local_host(self):
        port = self.server.server_port
        names = {f"127.0.0.1:{port}", f"localhost:{port}"}
        if port == 80:
            names.update({"127.0.0.1", "localhost"})
        return self.headers.get("Host") in names

    def grading(self, unit, action=None):
        from grader.web import RequestError, desk, engine
        try:
            if unit not in engine.IDS:
                raise RequestError(404, "Unknown course unit.")
            if action is None:
                result = desk.state(unit)
            else:
                if self.headers.get("Origin") != "http://" + self.headers["Host"]:
                    raise RequestError(403, "Open the grading form on the local dashboard.")
                if self.headers.get_content_type() != "application/json":
                    raise RequestError(415, "Use the dashboard grading form.")
                size = int(self.headers.get("Content-Length", "0"))
                if not 0 < size <= 16384:
                    raise RequestError(400, "Invalid grading request size.")
                result = desk.submit(unit, action, json.loads(self.rfile.read(size)))
            self.send_body(json.dumps(result).encode(), "application/json")
        except (RequestError, OSError, ValueError) as error:
            status = error.status if isinstance(error, RequestError) else 400
            self.send_body(json.dumps({"error": str(error)}).encode(), "application/json", status)

    def do_POST(self):
        if not self.local_host():
            self.send_error(403)
            return
        match = re.fullmatch(r"/api/grading/([a-z0-9]+)/(save|run)", urlsplit(self.path).path)
        if match:
            self.grading(*match.groups())
        else:
            self.send_error(404)

    def do_GET(self):
        if not self.local_host():
            self.send_error(403)
            return
        route = unquote(urlsplit(self.path).path)
        grading = re.fullmatch(r"/api/grading/([a-z0-9]+)", route)
        if grading:
            self.grading(grading[1])
            return
        if route == "/api/grades":
            grades = {}
            for path in sorted((ROOT / ".study" / "grades").glob("*.json")):
                try:
                    report = json.loads(path.read_text(encoding="utf8"))
                    if not isinstance(report, dict) or report.get("unit") != path.stem:
                        continue
                    grades[path.stem] = {k: report[k] for k in ("status", "passed", "total", "checked_at")}
                except (OSError, ValueError, KeyError):
                    continue
            self.send_body(json.dumps(grades).encode(), "application/json")
            return
        if route == "/api/workspace":
            data = {"path": str(ROOT)}
            self.send_body(json.dumps(data).encode(), "application/json")
            return
        if route == "/api/files":
            paths = []
            for directory, dirs, names in os.walk(COURSEWORK):
                dirs[:] = sorted(d for d in dirs if d not in BLOCKED and not d.startswith("."))
                for name in sorted(names):
                    relative = (Path(directory) / name).relative_to(ROOT).as_posix()
                    if course_file(relative):
                        paths.append(relative)
            self.send_body(json.dumps(paths).encode(), "application/json")
            return
        if route in ["/", "/index.html"]:
            path = DASHBOARD / "index.html"
        elif re.fullmatch(r"/dashboard/[a-zA-Z0-9_-]+\.(?:js|css|json|svg)", route):
            path = DASHBOARD / route.rsplit("/", 1)[1]
        elif route.startswith("/coursework/"):
            path = course_file(route.lstrip("/"))
        else:
            path = None
        if not path or not path.is_file():
            self.send_error(404)
            return
        kind = mimetypes.guess_type(path.name)[0] or "text/plain"
        if path.is_relative_to(COURSEWORK):
            kind = "text/plain"  # Local sources are inspected as text.
        self.send_body(path.read_bytes(), kind + "; charset=utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=6161)
    parser.add_argument("--open", action="store_true", help="open the dashboard in your browser")
    parser.add_argument("--init", action="store_true", help="prepare the local IDE workspace and exit")
    args = parser.parse_args()
    try:
        prepare_workspace()
    except OSError as err:
        parser.exit(1, f"Could not prepare the local workspace: {err}\n")
    if args.init:
        print(f"Open {ROOT / 'Cargo.toml'} in your IDE.")
        parser.exit(0)
    try:
        server = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    except OSError as err:
        # A second double-click should reopen this checkout's running dashboard.
        existing = f"http://127.0.0.1:{args.port}/"
        if args.open:
            try:
                with urlopen(existing + "api/workspace", timeout=1) as response:
                    same_checkout = json.load(response).get("path") == str(ROOT)
                if same_checkout:
                    webbrowser.open(existing)
                    parser.exit(0)
            except (URLError, OSError, ValueError, AttributeError):
                pass
        parser.exit(1, f"Could not open port {args.port}: {err}. Choose another with --port.\n")
    url = f"http://127.0.0.1:{server.server_port}/"
    print(f"CS 61B in Rust: {url}\nPress Ctrl+C to close.", flush=True)
    if args.open:
        webbrowser.open(url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
