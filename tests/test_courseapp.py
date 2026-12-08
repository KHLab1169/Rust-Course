"""Tests for the local server (courseapp.py) and start.py's options.

    uv run python -m unittest discover -s tests

Each test starts a real server on a free port in a temporary folder, and talks to it over HTTP.
"""

import http.client
import json
import os
import sys
import tempfile
import threading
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
        self.server.voice = fake_voice(self.folder)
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

    def test_speak(self):
        self.assertEqual(self.request("GET", "/api/speak")[2], {"ok": True, "voice": "en_US-test-medium"})
        status, head, audio = self.request("POST", "/api/speak", {"text": "Hello there."})
        self.assertEqual((status, head.get("Content-Type")), (200, "audio/wav"))
        self.assertTrue(audio.startswith(b"RIFF"))
        with open(os.path.join(self.folder, "spoken.txt"), encoding="utf-8") as f:
            self.assertEqual(f.read(), "Hello there.")  # the text reached Piper on stdin

    def test_speak_refuses(self):
        self.assertEqual(
            self.request("POST", "/api/speak", {"text": "hi"}, origin="https://evil.example")[0], 403
        )
        self.assertEqual(self.request("POST", "/api/speak", {"text": "  "})[0], 400)
        self.assertEqual(self.request("POST", "/api/speak", {"words": "hi"})[0], 400)
        too_long = "a" * (courseapp.MAX_SPEAK_CHARS + 1)
        self.assertEqual(self.request("POST", "/api/speak", {"text": too_long})[0], 413)

    def test_speak_without_piper(self):
        self.server.voice.program = "/nonexistent/piper"
        self.assertEqual(self.request("GET", "/api/speak")[2], {"ok": False, "reason": "no_piper"})
        self.server.voice.program = None
        self.assertEqual(self.request("GET", "/api/speak")[2], {"ok": False, "reason": "no_piper"})
        self.assertEqual(
            self.request("POST", "/api/speak", {"text": "hi"})[0:3:2], (503, {"error": "no_piper"})
        )


def fake_voice(folder):
    """A LocalVoice whose "piper" is a small script: it saves the text it was given and writes a
    tiny WAV file where -f says, the way the real program does."""
    script = os.path.join(folder, "fake-piper")
    with open(script, "w") as f:
        f.write(
            "#!/bin/sh\n"
            'while [ $# -gt 0 ]; do [ "$1" = -f ] && out="$2"; shift; done\n'
            f'cat > "{folder}/spoken.txt"\n'
            "printf 'RIFF....WAVEfmt ' > \"$out\"\n"
        )
    os.chmod(script, 0o755)
    model = os.path.join(folder, "voices", "en_US-test-medium.onnx")
    os.makedirs(os.path.dirname(model))
    for path in (model, model + ".json"):  # a voice is the model and its settings file
        open(path, "wb").close()
    return courseapp.LocalVoice(folder, {"COURSE_TTS_PIPER": script})

    def test_voice_needs_its_settings_file(self):
        os.remove(self.server.voice.voice + ".json")
        self.assertEqual(self.request("GET", "/api/speak")[2], {"ok": False, "reason": "no_voice"})


class VoiceSearchTest(unittest.TestCase):
    def test_prefers_known_english_voices(self):
        folder = tempfile.mkdtemp()
        for name in ("de_DE-thorsten-medium", "en_GB-alan-low", "en_US-amy-medium"):
            path = os.path.join(folder, "voices", name.split("-")[0], name + ".onnx")
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "wb").close()
        # Look only in the test folder, not in voices installed on this computer.
        with unittest.mock.patch.object(courseapp.LocalVoice, "VOICE_DIRS", ["{folder}/voices"]):
            voice = courseapp.LocalVoice(folder, {"COURSE_TTS_PIPER": "/bin/true"})
        self.assertTrue(voice.voice.endswith("en_US-amy-medium.onnx"))

    def test_finds_piper_installed_by_pipx(self):
        # Started from the app menu, the course doesn't get a terminal's PATH; ~/.local/bin is
        # where pipx puts piper, so it's checked directly.
        home = tempfile.mkdtemp()
        program = os.path.join(home, ".local", "bin", "piper")
        os.makedirs(os.path.dirname(program))
        with open(program, "w") as f:
            f.write("#!/bin/sh\n")
        os.chmod(program, 0o755)
        with unittest.mock.patch.dict(os.environ, {"HOME": home, "PATH": "/nonexistent"}):
            self.assertEqual(courseapp.LocalVoice(home, {}).program, program)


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
