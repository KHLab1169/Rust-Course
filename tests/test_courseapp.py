"""Tests for the local server (courseapp.py) and start.py's options.

    uv run python -m unittest discover -s tests

Each test starts a real server on a free port in a temporary folder, and talks to it over HTTP.
"""

import functools
import hashlib
import http.client
import http.server
import json
import os
import sys
import tempfile
import threading
import time
import unittest
import unittest.mock
import urllib.error
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import courseapp  # noqa: E402
import start  # noqa: E402


class ServerTest(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp()
        self.server = courseapp.CourseServer(self.folder, 0)
        self.server.ta = courseapp.LocalTA({"OLLAMA_HOST": "http://127.0.0.1:9"})  # nothing listens there
        self.server.voicepack = courseapp.VoicePack(os.path.join(self.folder, "voice"), [])
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = self.server.url.rstrip("/")

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()

    def request(self, method, path, body=None, origin="same", content_type="application/json", timeout=10):
        """(status, headers, parsed JSON or raw bytes)"""
        headers = {}
        if content_type:
            headers["Content-Type"] = content_type
        if origin == "same":
            headers["Origin"] = f"http://127.0.0.1:{self.server.port}"
        elif origin:
            headers["Origin"] = origin
        data = body if isinstance(body, bytes) or body is None else json.dumps(body).encode()
        req = urllib.request.Request(self.base + path, data=data, method=method, headers=headers)
        try:
            with urllib.request.urlopen(req, timeout=timeout) as reply:
                status, head, raw = reply.status, reply.headers, reply.read()
        except urllib.error.HTTPError as e:
            with e:  # an error reply is still an open response; close it
                status, head, raw = e.code, e.headers, e.read()
        if head.get("Content-Type") == "application/json":
            return status, head, json.loads(raw)
        return status, head, raw

    def test_progress_starts_empty(self):
        self.assertEqual(self.request("GET", "/api/progress")[2], {"data": None})

    def test_progress_round_trip_keeps_a_backup(self):
        first, second = {"state": {"done": ["1.1"]}}, {"state": {"done": ["1.1", "1.2"]}}
        self.assertEqual(self.request("POST", "/api/progress", first)[0], 200)
        self.assertEqual(self.request("POST", "/api/progress", second)[0], 200)
        self.assertEqual(self.request("GET", "/api/progress")[2], {"data": second})
        with open(os.path.join(self.folder, "my-progress.bak.json"), encoding="utf-8") as f:
            self.assertEqual(json.load(f), first)

    def test_unreadable_progress_file_gives_a_warning(self):
        with open(os.path.join(self.folder, "my-progress.json"), "w") as f:
            f.write("{not json")
        reply = self.request("GET", "/api/progress")[2]
        self.assertIsNone(reply["data"])
        self.assertIn("warning", reply)

    def test_other_websites_cannot_write(self):
        body = {"state": {}}
        self.assertEqual(self.request("POST", "/api/progress", body, origin="https://evil.example")[0], 403)
        self.assertEqual(self.request("POST", "/api/progress", body, origin=None)[0], 403)
        self.assertEqual(self.request("POST", "/api/progress", body, content_type="text/plain")[0], 403)
        self.assertFalse(os.path.exists(os.path.join(self.folder, "my-progress.json")))

    def test_bad_progress_bodies(self):
        self.assertEqual(self.request("POST", "/api/progress", b"{not json")[0], 400)
        self.assertEqual(self.request("POST", "/api/progress", {"state": "nope"})[0], 400)
        self.assertEqual(self.request("POST", "/api/progress", [1, 2])[0], 400)

    def test_too_large(self):
        # Refused from the Content-Length header alone, before reading the body, so send no body.
        conn = http.client.HTTPConnection("127.0.0.1", self.server.port, timeout=10)
        conn.putrequest("POST", "/api/progress")
        conn.putheader("Origin", f"http://127.0.0.1:{self.server.port}")
        conn.putheader("Content-Type", "application/json")
        conn.putheader("Content-Length", str(courseapp.MAX_PROGRESS_BYTES + 1))
        conn.endheaders()
        self.assertEqual(conn.getresponse().status, 413)
        conn.close()

    def test_unknown_post_is_404(self):
        self.assertEqual(self.request("POST", "/api/nothing", {})[0], 404)

    def test_files_are_served_with_types_browsers_need(self):
        with open(os.path.join(self.folder, "x.wasm"), "wb") as f:
            f.write(b"\0asm")
        status, head, raw = self.request("GET", "/x.wasm", content_type=None)
        self.assertEqual((status, head.get("Content-Type"), raw), (200, "application/wasm", b"\0asm"))

    def test_ta_without_ollama(self):
        self.assertEqual(self.request("GET", "/api/ta")[2], {"ok": False, "reason": "no_ollama"})
        status, _, reply = self.request("POST", "/api/ta", {"messages": "hello"})
        self.assertEqual((status, reply), (503, {"error": "no_ollama"}))
        self.assertEqual(self.request("POST", "/api/ta", {"messages": []})[0], 400)

    def test_voicepack_status_and_files(self):
        pack = self.server.voicepack = voice_pack(self.folder)
        status, _, reply = self.request("GET", "/api/voicepack")
        self.assertEqual((status, reply["installed"], reply["downloading"]), (200, False, False))
        self.assertEqual(self.request("GET", "/voicepack/a.js")[0], 404)  # not downloaded yet
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(self.request("GET", "/api/voicepack")[2]["installed"])
        status, head, body = self.request("GET", "/voicepack/a.js", content_type=None)
        self.assertEqual(
            (status, head.get("Content-Type"), body), (200, "text/javascript", b"console.log(1)")
        )
        self.assertEqual(self.request("GET", "/voicepack/../courseapp.py")[0], 404)  # only listed files
        self.assertEqual(self.request("GET", "/voicepack/other.js")[0], 404)

    def test_voicepack_actions(self):
        self.server.voicepack = voice_pack(self.folder)
        self.assertEqual(self.request("POST", "/api/voicepack", {"action": "download"})[0], 200)
        wait_for(lambda: self.server.voicepack.installed())
        self.assertEqual(self.request("POST", "/api/voicepack", {"action": "remove"})[2]["installed"], False)
        self.assertEqual(self.request("POST", "/api/voicepack", {"action": "fly"})[0], 400)
        self.assertEqual(
            self.request("POST", "/api/voicepack", {"action": "download"}, origin="https://evil.example")[0],
            403,
        )


def wait_for(condition, seconds=10):
    deadline = time.time() + seconds
    while not condition():
        if time.time() > deadline:
            raise AssertionError("timed out")
        time.sleep(0.05)


def voice_pack(folder, files=None):
    """A VoicePack whose files come from a small local server, like the real one from the internet."""
    src = os.path.join(folder, "upstream")
    os.makedirs(src, exist_ok=True)
    files = files or {"a.js": b"console.log(1)", "b.onnx": b"\0model"}
    for name, data in files.items():
        with open(os.path.join(src, name), "wb") as f:
            f.write(data)
    upstream = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(QuietFiles, directory=src))
    threading.Thread(target=upstream.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{upstream.server_address[1]}/"
    listed = [(n, base + n, hashlib.sha256(d).hexdigest(), len(d)) for n, d in files.items()]
    return courseapp.VoicePack(os.path.join(folder, "voice"), listed)


class QuietFiles(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


class VoicePackTest(unittest.TestCase):
    def test_refuses_a_file_that_does_not_match_its_fingerprint(self):
        folder = tempfile.mkdtemp()
        pack = voice_pack(folder)
        name, url, _, size = pack.files[1]
        pack.files[1] = (name, url, "0" * 64, size)  # as if the file had been changed on the way
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertFalse(pack.installed())
        self.assertIn("fingerprint", pack.status()["error"])
        self.assertFalse(os.path.exists(os.path.join(pack.folder, "b.onnx")))
        self.assertFalse(os.path.exists(os.path.join(pack.folder, "b.onnx.part")))

    def test_default_folder_is_outside_the_course(self):
        with unittest.mock.patch.dict(os.environ, {"XDG_DATA_HOME": "/data"}):
            if os.name != "nt" and sys.platform != "darwin":
                self.assertEqual(courseapp.default_voice_folder(), "/data/course-voice")


class PidFileTest(unittest.TestCase):
    def test_stop_with_nothing_running(self):
        pidfile = courseapp.PidFile(tempfile.mkdtemp())
        self.assertFalse(pidfile.stop_server())

    def test_write_and_clear(self):
        pidfile = courseapp.PidFile(tempfile.mkdtemp())
        pidfile.write()
        with open(pidfile.path) as f:
            self.assertEqual(int(f.read()), os.getpid())
        pidfile.clear()
        self.assertFalse(os.path.exists(pidfile.path))


class ChatMessagesTest(unittest.TestCase):
    def test_shapes(self):
        self.assertEqual(courseapp.chat_messages({"messages": "hi"}), [{"role": "user", "content": "hi"}])
        self.assertEqual(
            courseapp.chat_messages({"messages": [{"content": 5}, "junk"]}),
            [{"role": "user", "content": "5"}],
        )
        for bad in ({}, {"messages": []}, {"messages": 3}, None):
            with self.assertRaises(courseapp.BadRequest):
                courseapp.chat_messages(bad)


class StartOptionsTest(unittest.TestCase):
    def test_options(self):
        self.assertFalse(start.parse_args([]).stop)
        self.assertTrue(start.parse_args(["--stop"]).stop)
        self.assertTrue(start.parse_args(["--no-browser"]).no_browser)

    def test_bad_options_are_refused(self):
        with open(os.devnull, "w") as quiet:
            saved, sys.stderr = sys.stderr, quiet
            try:
                for argv in (["--stop", "--no-browser"], ["--bogus"]):
                    with self.assertRaises(SystemExit):
                        start.parse_args(argv)
            finally:
                sys.stderr = saved


if __name__ == "__main__":
    unittest.main()
