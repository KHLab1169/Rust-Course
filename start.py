#!/usr/bin/env python3
"""Start the Rust Course on this computer.

Serves this folder at http://127.0.0.1:8766 and opens it in your browser.
Keep this window open while you study; close it (or press Ctrl+C) to stop.
Started from the app menu, it runs without a window: use "Stop the course" there, or
python3 start.py --stop.

Your progress is also saved in my-progress.json in this folder (see courseapp.py), and the
Run buttons on examples and exercises compile and run code here through api/run.

If Rust is installed (rustc on the PATH or in ~/.cargo/bin), the course can also compile your
answers and run the exercise tests here, through api/grade, and show Clippy's style notes through
api/style. Only the course page itself may call them.
"""

import argparse
import os
import sys
import threading
import webbrowser
from typing import Any

import courseapp  # next to this file; Python looks in the script's own folder first
import rsgrade

NAME = "Rust Course"
# The port stays the same every time on purpose: the browser keeps progress per address, so a
# different port would look like a fresh start.
PORT = 8766
HERE = os.path.dirname(os.path.abspath(__file__))
MAX_CODE_REQUEST_BYTES = 512 * 1024
# Compiling is heavy; at most two at once keeps the computer responsive if many requests arrive.
COMPILING = threading.Semaphore(2)


class RustCourseHandler(courseapp.CourseHandler):
    """The shared course endpoints, plus compiling and running Rust code with rustc."""

    ROUTES = {
        **courseapp.CourseHandler.ROUTES,
        ("GET", "/api/rust"): "get_rust",
        ("POST", "/api/grade"): "post_grade",
        ("POST", "/api/style"): "post_style",
        ("POST", "/api/run"): "post_run",
    }

    def get_rust(self) -> courseapp.Reply:
        """Whether Rust is installed, and its version."""
        return 200, rsgrade.status()

    def post_grade(self) -> courseapp.Reply:
        code, spec = self.read_code()
        with COMPILING:
            return 200, rsgrade.grade(code, spec)

    def post_style(self) -> courseapp.Reply:
        code, spec = self.read_code()
        with COMPILING:
            return 200, {"notes": rsgrade.style_for(code, spec)}

    def post_run(self) -> courseapp.Reply:
        code, stdin = self.read_program()
        with COMPILING:
            return 200, rsgrade.run(code, stdin=stdin)

    def read_request(self) -> dict:
        """The request. Only the course page may ask this computer to compile: read_json() refuses
        requests from other websites."""
        request = self.read_json(MAX_CODE_REQUEST_BYTES)
        if not isinstance(request, dict) or not isinstance(request.get("code") or "", str):
            raise courseapp.BadRequest(400, "bad request")
        return request

    def read_code(self) -> tuple[str, Any]:
        """(code, spec) from the request."""
        request = self.read_request()
        spec = request.get("spec") or {}
        if not isinstance(spec, dict) or not isinstance(spec.get("cases"), list):
            raise courseapp.BadRequest(400, "bad request")
        return request.get("code") or "", spec

    def read_program(self) -> tuple[str, str]:
        """(code, what the program can read from its input) from the request."""
        request = self.read_request()
        stdin = request.get("stdin") or ""
        if not isinstance(stdin, str):
            raise courseapp.BadRequest(400, "bad request")
        return request.get("code") or "", stdin


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=f"Start the {NAME} at http://127.0.0.1:{PORT}/")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--stop", action="store_true", help="stop a course started from the app menu")
    action.add_argument(
        "--no-browser",
        action="store_true",
        help="don't open the browser (the automatic checks start it this way)",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    if args.stop:
        if courseapp.PidFile(HERE).stop_server(PORT):
            print(f"The {NAME} stopped.")
        elif courseapp.course_at(PORT):
            print(
                f"A copy of the {NAME} is running at http://127.0.0.1:{PORT}/, but it was started from"
                " another folder. Run start.py --stop in that folder, or close its terminal window."
            )
        else:
            print(f"The {NAME} does not seem to be running.")
        return 0
    try:
        server = courseapp.CourseServer(HERE, PORT, RustCourseHandler)
    except OSError:
        return port_busy(open_browser=not args.no_browser)
    rust = rsgrade.status()
    print(f"{NAME} is running at {server.url}")
    if server.voicepack.installed():
        print(f"Reading voice for Listen: natural ({server.voicepack.VOICE})")
    else:
        print(
            'Reading voice for Listen: your browser\'s (press "Get the natural voice" in the course for a better one)'
        )
    if rust.get("rust"):
        print(f"Autograding: on ({rust['version']})")
    else:
        print(
            "Autograding: off (Rust isn't installed; see https://rustup.rs). Test in Playground still works."
        )
    print("Leave this window open while you study. Press Ctrl+C to stop.")
    server.run(open_browser=not args.no_browser)
    return 0


def port_busy(open_browser: bool = True) -> int:
    """Explain why the course can't start: its port is taken. Usually that's another copy of the
    course, often an older version still running after a new one was installed."""
    url = f"http://127.0.0.1:{PORT}/"
    running = courseapp.course_at(PORT)
    if not running:
        print(f"Port {PORT} is used by another program, so the {NAME} can't start. Close it and try again.")
        return 1
    older = "an older version of " if running == "older" else ""
    print(f"Port {PORT} is busy: {older}the {NAME} is already running at {url}")
    print(
        "If that is an older copy, stop it first, then start this one again: run start.py --stop in"
        " the folder it was started from (or use its app menu's Stop the course), or close its"
        " terminal window."
    )
    if open_browser:
        webbrowser.open(url)
    return 0


if __name__ == "__main__":
    sys.exit(main())
