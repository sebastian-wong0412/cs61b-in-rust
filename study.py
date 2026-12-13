"""Serve the local course dashboard using only Python's standard library."""
import argparse
import json
import mimetypes
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import sys
import tempfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote, urlsplit
from urllib.error import URLError
from urllib.request import ProxyHandler, build_opener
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


class CourseServer(ThreadingHTTPServer):
    # Only one checkout may own a port, including on Unix Python builds that enable SO_REUSEPORT.
    allow_reuse_port = False

    def server_bind(self):
        if os.name == "nt":
            # A second double-click must reopen the listener that owns this port.
            self.allow_reuse_address = False
            self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
        super().server_bind()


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

    def read_action(self):
        from grader.web import RequestError
        size = int(self.headers.get("Content-Length", "0"))
        if not 0 < size <= 16384:
            raise RequestError(400, "Invalid request size.")
        # An unread request body can cause a TCP reset on Windows, hiding a 4xx response.
        raw = self.rfile.read(size)
        if self.headers.get("Origin") != "http://" + self.headers["Host"]:
            raise RequestError(403, "Use the local dashboard for this action.")
        if self.headers.get_content_type() != "application/json":
            raise RequestError(415, "The dashboard expects a JSON request.")
        return json.loads(raw)

    def course_action(self, unit=None, action=None):
        from grader.web import RequestError, desk, engine
        try:
            payload = self.read_action() if action else None
            if action == "exit":
                if payload != {}:
                    raise RequestError(400, "Invalid exit request.")
                desk.begin_exit()
                try:
                    self.send_body(b'{"closing":true}', "application/json")
                finally:
                    self.server.shutdown()
                return
            if unit not in engine.IDS:
                raise RequestError(404, "Unknown course unit.")
            if action is None:
                result = desk.state(unit)
            else:
                result = desk.submit(unit, action, payload)
            self.send_body(json.dumps(result).encode(), "application/json")
        except (RequestError, OSError, ValueError) as error:
            status = error.status if isinstance(error, RequestError) else 400
            self.send_body(json.dumps({"error": str(error)}).encode(), "application/json", status)

    def do_POST(self):
        if not self.local_host():
            self.send_error(403)
            return
        route = urlsplit(self.path).path
        if route == "/api/exit":
            self.course_action(action="exit")
            return
        match = re.fullmatch(r"/api/grading/([a-z0-9]+)/(save|run)", route)
        if match:
            self.course_action(*match.groups())
        else:
            self.send_error(404)

    def do_GET(self):
        if not self.local_host():
            self.send_error(403)
            return
        route = unquote(urlsplit(self.path).path)
        grading = re.fullmatch(r"/api/grading/([a-z0-9]+)", route)
        if grading:
            self.course_action(grading[1])
            return
        if route == "/api/grades":
            from grade import PRIVATE, read_report
            grades = {}
            # Prefer a full result. Before that run, show the week checked so far.
            for folder in ("grades", "milestones"):
                fields = ("status", "passed", "total", "checked_at")
                if folder == "milestones":
                    fields += ("milestone", "week")
                for path in (PRIVATE / folder).glob("*.json"):
                    if path.stem in grades:
                        continue
                    try:
                        report = read_report(path)
                        if report and report.get("unit") == path.stem:
                            grades[path.stem] = {k: report[k] for k in fields}
                    except (OSError, ValueError, KeyError):
                        continue
            self.send_body(json.dumps(grades).encode(), "application/json")
            return
        if route == "/api/workspace":
            launcher = "Study.cmd" if os.name == "nt" else "Study.command" if sys.platform == "darwin" else "Study.sh"
            data = {"path": str(ROOT), "launcher": launcher}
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
        elif re.fullmatch(r"/textbook/[0-9]{2}\.md", route):
            path = ROOT / route.lstrip("/")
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


def launch_background(port):
    options = ({"creationflags": subprocess.CREATE_NO_WINDOW} if os.name == "nt"
               else {"start_new_session": True})
    child = subprocess.Popen(
        [sys.executable, str(Path(__file__).resolve()), "--port", str(port), "--notify-launcher"],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, **options,
    )
    # The child reports readiness after binding, including when it reuses a running instance.
    with child.stdout as pipe:
        line = pipe.readline()
    if not line:
        raise OSError("The background dashboard could not start.")
    result = json.loads(line)
    if "error" in result:
        raise OSError(result["error"])
    return result["url"]


def notify_launcher(result):
    try:
        print(json.dumps(result), flush=True)
    except OSError:
        pass  # The user may already have closed the launcher.


def serve(args):
    prepare_workspace()
    if args.init:
        print(f"Open {ROOT / 'Cargo.toml'} in your IDE.")
        return
    try:
        server = CourseServer(("127.0.0.1", args.port), Handler)
    except OSError as err:
        existing = f"http://127.0.0.1:{args.port}/"
        if args.open or args.notify_launcher:
            try:
                local = build_opener(ProxyHandler({}))
                with local.open(existing + "api/workspace", timeout=1) as response:
                    same_checkout = json.load(response).get("path") == str(ROOT)
                if same_checkout:
                    if args.notify_launcher:
                        notify_launcher({"url": existing})
                    else:
                        webbrowser.open(existing)
                    return
            except (URLError, OSError, ValueError, AttributeError):
                pass
        raise OSError(f"Could not open port {args.port}. Choose another with --port. {err}") from err
    with server:
        url = f"http://127.0.0.1:{server.server_port}/"
        if args.notify_launcher:
            notify_launcher({"url": url})
        else:
            print(f"CS 61B in Rust: {url}\nSelect Exit course in the dashboard to stop.", flush=True)
        if args.open:
            webbrowser.open(url)
        server.serve_forever(poll_interval=0.1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=6161)
    parser.add_argument("--open", action="store_true", help="open the dashboard in your browser")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--background", action="store_true", help="start the dashboard as a background process")
    modes.add_argument("--init", action="store_true", help="prepare the local IDE workspace and exit")
    modes.add_argument("--notify-launcher", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    try:
        if args.background:
            url = launch_background(args.port)
            print(f"CS 61B in Rust: {url}", flush=True)
            if args.open:
                webbrowser.open(url)
        else:
            serve(args)
    except OSError as err:
        if args.notify_launcher:
            notify_launcher({"error": str(err)})
        parser.exit(1, f"{err}\n")
    except KeyboardInterrupt:
        pass
