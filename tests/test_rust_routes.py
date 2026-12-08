"""Tests for the Rust course's own endpoints in start.py (compile, grade, style, run).

uv run python -m unittest discover -s tests
"""

import os
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from test_courseapp import ServerTest  # noqa: E402

import courseapp  # noqa: E402
import rsgrade  # noqa: E402
import start  # noqa: E402

HELLO = 'fn main() {\n    println!("hello");\n}\n'


class RustRoutesTest(ServerTest):
    """Also reruns every shared endpoint test, through the Rust handler."""

    def setUp(self):
        self.folder = tempfile.mkdtemp()
        self.server = courseapp.CourseServer(self.folder, 0, start.RustCourseHandler)
        self.server.ta = courseapp.LocalTA({"OLLAMA_HOST": "http://127.0.0.1:9"})
        self.server.voicepack = courseapp.VoicePack(os.path.join(self.folder, "voice"), [])
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = self.server.url.rstrip("/")

    def test_rust_status(self):
        status, _, reply = self.request("GET", "/api/rust")
        self.assertEqual(status, 200)
        self.assertIn("rust", reply)

    def test_other_websites_cannot_compile(self):
        for path in ("/api/run", "/api/grade", "/api/style"):
            status = self.request("POST", path, {"code": HELLO}, origin="https://evil.example")[0]
            self.assertEqual(status, 403, path)

    def test_bad_requests(self):
        self.assertEqual(self.request("POST", "/api/run", [1])[0], 400)
        self.assertEqual(self.request("POST", "/api/run", {"code": 5})[0], 400)
        self.assertEqual(self.request("POST", "/api/grade", {"code": HELLO})[0], 400)  # no spec
        self.assertEqual(self.request("POST", "/api/style", {"code": HELLO, "spec": {"cases": 1}})[0], 400)

    @unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
    def test_run(self):
        # The first compile on a fresh machine can take a while; rsgrade itself allows 120 seconds.
        status, _, reply = self.request("POST", "/api/run", {"code": HELLO}, timeout=150)
        self.assertEqual(status, 200)
        self.assertIn("hello", str(reply))


del ServerTest  # only the base class here; test_courseapp runs it on its own

if __name__ == "__main__":
    unittest.main()
