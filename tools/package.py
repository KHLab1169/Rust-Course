"""Build the offline packages learners download, and check that they start.

    uv run python -m tools.package                  # build/packages/<Course>-<YYYY-MM-DD-HHMM>.tar.gz and .zip
    uv run python -m tools.package --out dist       # somewhere else (CI attaches these to a release)
    uv run python -m tools.package --no-check       # build only

The files come from HEAD through git archive, never from the working folder, so an uncommitted
change or a stray my-progress.json can't end up in a package. Commit first.

The name carries HEAD's commit time (UTC), so a newer download is never confused with an older one,
and building the same commit twice gives the same name. Both archives unpack to one folder named
after the course, as learners expect.

The check unpacks the .tar.gz, starts it the way a learner does (start.py, here with --no-browser),
asks for index.html and /api/voicepack, and stops it with start.py --stop. The course's port must be
free: stop a running course first.

The file is the same in both course repositories; page/course.json says which course this is.
"""

import argparse
import datetime
import http.client
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent

# What learners need, and nothing else (no tools, tests or page sources).
COMMON_FILES = [
    "README.md",
    "SECURITY.md",
    "courseapp.py",
    "icon.svg",
    "index.html",
    "install-linux.sh",
    "start-mac-linux.command",
    "start-windows.bat",
    "start.py",
    "vendor",
    "voice-worker.js",
]
COURSES = {
    "py": {"name": "Python-Course", "port": 8765, "extra": ["py-worker.js", "pyodide"]},
    "rs": {"name": "Rust-Course", "port": 8766, "extra": ["rsgrade.py"]},
}
# Files the page loads by name; any of these that index.html mentions must be in the package.
# (voice-worker.js was once added to the course and nearly left out of the package.)
WEB_FILE = re.compile(r"\.(js|mjs|css|svg|wasm|json)$")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def course_settings() -> dict:
    language = json.loads((ROOT / "page" / "course.json").read_text(encoding="utf-8"))["language"]
    return COURSES[language]


def package_paths(course: dict) -> list[str]:
    """The paths to package, after checking they exist in HEAD and that nothing the page needs is missing."""
    paths = COMMON_FILES + course["extra"]
    in_head = set(git("ls-tree", "--name-only", "HEAD").split())
    missing = [p for p in paths if p not in in_head]
    if missing:
        raise SystemExit(f"Not in HEAD, so the package can't include them: {', '.join(missing)}")
    page = git("show", "HEAD:index.html")
    forgotten = [
        name
        for name in sorted(in_head - set(paths))
        if WEB_FILE.search(name) and re.search(rf"[\"'/]{re.escape(name)}[\"']", page)
    ]
    if forgotten:
        raise SystemExit(
            f"index.html loads {', '.join(forgotten)}, which the package leaves out: add to the lists"
        )
    return paths


def stamp() -> str:
    """HEAD's commit time in UTC, as YYYY-MM-DD-HHMM."""
    seconds = int(git("show", "-s", "--format=%ct", "HEAD"))
    return datetime.datetime.fromtimestamp(seconds, datetime.UTC).strftime("%Y-%m-%d-%H%M")


def build(out: pathlib.Path, course: dict, paths: list[str]) -> list[pathlib.Path]:
    out.mkdir(parents=True, exist_ok=True)
    base = f"{course['name']}-{stamp()}"
    built = []
    for fmt in ("tar.gz", "zip"):
        target = out / f"{base}.{fmt}"
        git(
            "archive",
            f"--format={fmt}",
            f"--prefix={course['name']}/",
            "-o",
            str(target),
            "HEAD",
            "--",
            *paths,
        )
        built.append(target)
    return built


def get(port: int, path: str) -> tuple[int, bytes]:
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    try:
        conn.request("GET", path)
        reply = conn.getresponse()
        return reply.status, reply.read()
    finally:
        conn.close()


def port_free(port: int) -> bool:
    try:
        get(port, "/")
    except OSError:
        return True
    return False


def check(archive: pathlib.Path, course: dict) -> None:
    """Unpack the archive, start the course from it, ask for the page and the voice status, stop it."""
    port = course["port"]
    folder = pathlib.Path(tempfile.mkdtemp(prefix="course-package-check-"))
    try:
        with tarfile.open(archive) as tar:
            tar.extractall(folder, filter="data")
        course_dir = folder / course["name"]
        server = subprocess.Popen(
            [sys.executable, "start.py", "--no-browser"],
            cwd=course_dir,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        try:
            deadline = time.monotonic() + 20
            while port_free(port):
                if server.poll() is not None or time.monotonic() > deadline:
                    output = server.stdout.read() if server.stdout else ""
                    raise SystemExit(f"The packaged course didn't start:\n{output}")
                time.sleep(0.2)
            status, page = get(port, "/index.html")
            if status != 200 or not page[:100].lower().startswith(b"<!doctype html>"):
                raise SystemExit(f"index.html answered {status}")
            status, body = get(port, "/api/voicepack")
            if status != 200 or "installed" not in json.loads(body):
                raise SystemExit(f"/api/voicepack answered {status}: {body[:200]!r}")
            stop = subprocess.run(
                [sys.executable, "start.py", "--stop"], cwd=course_dir, capture_output=True, text=True
            )
            server.wait(timeout=15)
            print(
                f"checked {archive.name}: started, served index.html and /api/voicepack, {stop.stdout.strip()}"
            )
        finally:
            if server.poll() is None:
                server.kill()
                server.wait()
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Build the offline packages from HEAD and check them.")
    parser.add_argument("--out", default=str(ROOT / "build" / "packages"), help="folder for the archives")
    parser.add_argument("--no-check", action="store_true", help="build only; don't start the result")
    args = parser.parse_args(argv)
    if git("status", "--porcelain", "--untracked-files=no").strip():
        print("Note: uncommitted changes are not packaged; the package is built from HEAD.")
    course = course_settings()
    if not args.no_check and not port_free(course["port"]):
        raise SystemExit(
            f"Port {course['port']} is busy: stop the running course first (start.py --stop), then try again."
        )
    built = build(pathlib.Path(args.out), course, package_paths(course))
    for archive in built:
        print(f"built {archive} ({archive.stat().st_size / 1_000_000:.1f} MB)")
    if not args.no_check:
        check(built[0], course)
    return 0


if __name__ == "__main__":
    sys.exit(main())
