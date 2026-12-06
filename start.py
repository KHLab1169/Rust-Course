#!/usr/bin/env python3
"""Start the Rust Course on this computer.

Serves this folder at http://127.0.0.1:8766 and opens it in your browser.
Keep this window open while you study; close it (or press Ctrl+C) to stop.
Started from the app menu, it runs without a window: use "Stop the course" there, or
python3 start.py --stop.

Your progress is also saved in my-progress.json in this folder (see courseapp.py), and the
Run buttons on examples compile and run them here through api/run.

If Rust is installed (rustc on the PATH or in ~/.cargo/bin), the course can also
compile your answers and run the exercise tests here, through api/grade, and show
Clippy's style notes through api/style. Only the course page itself may call them.

The port stays the same every time on purpose: your browser keeps your
progress per address, so a different port would look like a fresh start.
"""

import http.server
import os
import sys
import threading
import webbrowser

PORT = 8766
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import courseapp  # noqa: E402
import rsgrade  # noqa: E402

GRADING = threading.Semaphore(2)  # at most two compilations at once
MAX_BODY = 512 * 1024


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".json": "application/json",
    }

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=HERE, **kwargs)

    def log_message(self, *args):  # keep the window quiet
        pass

    # The JSON endpoints the page uses; every other GET serves a file from this folder.
    ROUTES = {
        ("GET", "/api/rust"): lambda h: (200, rsgrade.status()),
        ("GET", "/api/progress"): lambda h: courseapp.progress_get(h, HERE),
        ("POST", "/api/progress"): lambda h: courseapp.progress_post(h, HERE, PORT),
        ("GET", "/api/ta"): lambda h: courseapp.ta_get(h),
        ("POST", "/api/ta"): lambda h: courseapp.ta_post(h, PORT),
        ("POST", "/api/grade"): lambda h: compile_request(h, "grade"),
        ("POST", "/api/style"): lambda h: compile_request(h, "style"),
        ("POST", "/api/run"): lambda h: compile_request(h, "run"),
    }

    def route(self, method):
        fn = self.ROUTES.get((method, self.path.split("?")[0]))
        if fn:
            courseapp.serve(self, lambda: fn(self))
        return fn is not None

    def do_GET(self):
        if not self.route("GET"):
            super().do_GET()

    def do_POST(self):
        if not self.route("POST"):
            courseapp.send_json(self, 404, {"error": "not found"})


def compile_request(handler, action):
    """Grade, style-check or run code with rustc. Only the course page may ask this computer to
    compile code: read_json checks the Origin, which other websites can't send."""
    req = courseapp.read_json(handler, PORT, MAX_BODY)
    code = req.get("code") or "" if isinstance(req, dict) else None
    spec = req.get("spec") or {} if isinstance(req, dict) else None
    if not isinstance(code, str):
        raise courseapp.BadRequest(400, "bad request")
    if action != "run" and (not isinstance(spec, dict) or not isinstance(spec.get("cases"), list)):
        raise courseapp.BadRequest(400, "bad request")
    with GRADING:
        if action == "run":
            return 200, rsgrade.run(code)
        if action == "grade":
            return 200, rsgrade.grade(code, spec)
        return 200, {"notes": rsgrade.style_for(code, spec)}


def main():
    if "--stop" in sys.argv:
        courseapp.stop(HERE, "The Rust Course")
    url = f"http://127.0.0.1:{PORT}/"
    try:
        server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    except OSError:
        print(f"Port {PORT} is busy. The course may already be running: {url}")
        webbrowser.open(url)
        sys.exit(0)
    courseapp.write_pid(HERE)
    st = rsgrade.status()
    print(f"Rust Course is running at {url}")
    print(
        f"Autograding: on ({st['version']})"
        if st.get("rust")
        else "Autograding: off (Rust isn't installed; see https://rustup.rs). Test in Playground still works."
    )
    print("Leave this window open while you study. Press Ctrl+C to stop.")
    if "--no-browser" not in sys.argv:  # the automatic checks start it without a browser
        threading.Timer(0.8, webbrowser.open, args=(url,)).start()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")
    finally:
        courseapp.clear_pid(HERE)


if __name__ == "__main__":
    main()
