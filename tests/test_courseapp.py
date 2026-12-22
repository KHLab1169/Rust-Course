"""Tests for the local server (courseapp.py) and start.py's options.

    uv run python -m unittest discover -s tests

Each test starts a real server on a free port in a temporary folder, and talks to it over HTTP.
"""

import email.utils
import functools
import hashlib
import http.client
import http.server
import io
import json
import os
import socket
import subprocess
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

    def test_browsers_check_for_a_newer_file_every_time(self):
        page = os.path.join(self.folder, "index.html")
        with open(page, "w") as f:
            f.write("old")
        status, head, _ = self.request("GET", "/?v=1")
        self.assertEqual((status, head.get_all("Cache-Control")), (200, ["no-cache"]))
        self.assertEqual(self.request("HEAD", "/")[1].get_all("Cache-Control"), ["no-cache"])
        self.assertEqual(self.request("GET", "/api/progress")[1].get_all("Cache-Control"), ["no-store"])
        # The browser asks whether its copy is still current: yes, then no after an update.
        req = urllib.request.Request(self.base + "/", headers={"If-Modified-Since": head["Last-Modified"]})
        with self.assertRaises(urllib.error.HTTPError) as unchanged:
            urllib.request.urlopen(req, timeout=10)
        with unchanged.exception as reply:
            self.assertEqual((reply.code, reply.headers["Cache-Control"]), (304, "no-cache"))
        with open(page, "w") as f:
            f.write("new")
        later = os.path.getmtime(page) + 60
        os.utime(page, (later, later))
        with urllib.request.urlopen(req, timeout=10) as reply:
            self.assertEqual(reply.read(), b"new")

    def test_the_page_address_changes_with_the_page(self):
        self.assertEqual(self.server.page_url(), self.server.url)  # no index.html: just the address
        page = os.path.join(self.folder, "index.html")
        with open(page, "w"):
            pass
        os.utime(page, (1000, 1000))
        self.assertEqual(self.server.page_url(), self.server.url + "?v=1000")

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

    def test_missing_or_damaged_progress_falls_back_to_the_backup(self):
        first, second = {"state": {"done": ["1.1"]}}, {"state": {"done": ["1.1", "1.2"]}}
        self.request("POST", "/api/progress", first)
        self.request("POST", "/api/progress", second)
        main = os.path.join(self.folder, "my-progress.json")
        with open(main, "w") as f:
            f.write("{not json")
        reply = self.request("GET", "/api/progress")[2]
        self.assertEqual(reply["data"], first)
        self.assertIn("backup", reply["warning"])
        os.remove(main)
        self.assertEqual(self.request("GET", "/api/progress")[2]["data"], first)

    def test_saves_at_the_same_time_all_succeed(self):
        # Two tabs, or the save on closing a tab, can arrive together; none may fail, and the
        # progress file must exist and be whole afterwards.
        statuses = []

        def save(i):
            statuses.append(
                self.request("POST", "/api/progress", {"state": {"i": i, "pad": "x" * 200_000}})[0]
            )

        threads = [threading.Thread(target=save, args=(i,)) for i in range(12)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(statuses, [200] * 12)
        for name in ("my-progress.json", "my-progress.bak.json"):
            with open(os.path.join(self.folder, name), encoding="utf-8") as f:
                self.assertIn(json.load(f)["state"]["i"], range(12))
        self.assertEqual([n for n in os.listdir(self.folder) if n.endswith(".tmp")], [])

    def test_other_host_names_are_refused(self):
        # DNS rebinding: a website points its own name at 127.0.0.1, and its page could then read
        # the replies. Such requests carry the website's name in the Host header.
        conn = http.client.HTTPConnection("127.0.0.1", self.server.port, timeout=10)
        for path in ("/api/progress", "/my-progress.json", "/"):
            conn.request("GET", path, headers={"Host": f"evil.example:{self.server.port}"})
            reply = conn.getresponse()
            reply.read()
            self.assertEqual(reply.status, 403, path)
        conn.request("GET", "/api/progress", headers={"Host": f"localhost:{self.server.port}"})
        reply = conn.getresponse()
        reply.read()
        self.assertEqual(reply.status, 200)
        conn.close()

    def test_stop_checks_the_server_before_stopping_it(self):
        pidfile = courseapp.PidFile(self.folder)
        pidfile.write(self.server.port)
        with unittest.mock.patch.object(courseapp.os, "kill") as kill:
            self.assertTrue(pidfile.stop_server())
        kill.assert_called_once_with(os.getpid(), courseapp.signal.SIGTERM)
        self.assertFalse(os.path.exists(pidfile.path))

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

    def test_negative_length_is_refused(self):
        # read(-1) would wait for the browser to close the connection; answer 400 at once instead.
        conn = http.client.HTTPConnection("127.0.0.1", self.server.port, timeout=10)
        conn.putrequest("POST", "/api/progress")
        conn.putheader("Origin", f"http://127.0.0.1:{self.server.port}")
        conn.putheader("Content-Type", "application/json")
        conn.putheader("Content-Length", "-1")
        conn.endheaders()
        self.assertEqual(conn.getresponse().status, 400)
        conn.close()

    def test_half_a_surrogate_pair_is_saved(self):
        # JavaScript strings can hold one (an emoji cut in two), and JSON.stringify escapes it.
        body = b'{"state": {"code": "smile \\ud83d"}}'
        self.assertEqual(self.request("POST", "/api/progress", body)[0], 200)
        self.assertEqual(
            self.request("GET", "/api/progress")[2], {"data": {"state": {"code": "smile \ud83d"}}}
        )

    def test_a_failed_save_is_answered(self):
        # The page shows the failure in its header (#46), so the server must answer, not hang up.
        full = OSError(28, "No space left on device")
        with unittest.mock.patch.object(self.server.progress, "save", side_effect=full):
            status, _, reply = self.request("POST", "/api/progress", {"state": {}})
        self.assertEqual(status, 500)
        self.assertIn("No space left on device", reply["error"])
        with unittest.mock.patch.object(self.server.progress, "load", side_effect=RuntimeError("bug")):
            status, _, reply = self.request("GET", "/api/progress")
        self.assertEqual(status, 500)
        self.assertIn("error", reply)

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


def voice_pack(folder, files=None, handler=None):
    """A VoicePack whose files come from a small local server, like the real one from the internet."""
    src = os.path.join(folder, "upstream")
    os.makedirs(src, exist_ok=True)
    files = files or {"a.js": b"console.log(1)", "b.onnx": b"\0model"}
    for name, data in files.items():
        with open(os.path.join(src, name), "wb") as f:
            f.write(data)
    upstream = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(handler or QuietFiles, directory=src)
    )
    threading.Thread(target=upstream.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{upstream.server_address[1]}/"
    listed = [(n, base + n, hashlib.sha256(d).hexdigest(), len(d)) for n, d in files.items()]
    return courseapp.VoicePack(os.path.join(folder, "voice"), listed)


class QuietFiles(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


class FlakyFiles(QuietFiles):
    """Serves files, but answers the first `fail_first` requests for each with `fail_status`, and a
    Retry-After header if `retry_after` is set."""

    fail_first = 1
    fail_status = 503
    retry_after = None
    seen = {}

    def do_GET(self):
        count = self.seen[self.path] = self.seen.get(self.path, 0) + 1
        if count > self.fail_first:
            super().do_GET()
        elif self.retry_after is None:
            self.send_error(self.fail_status)
        else:
            self.send_response(self.fail_status)
            self.send_header("Retry-After", self.retry_after)
            self.send_header("Content-Length", "0")
            self.end_headers()


class CutOffFiles(QuietFiles):
    """Serves files, but the first request for each sends half of it and closes the connection."""

    seen = {}

    def do_GET(self):
        count = self.seen[self.path] = self.seen.get(self.path, 0) + 1
        if count > 1:
            return super().do_GET()
        with open(self.translate_path(self.path), "rb") as f:
            data = f.read()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data[: len(data) // 2])
        self.close_connection = True


def flaky_voice_pack(folder, fail_first, fail_status, retry_after=None):
    """A voice_pack() whose server fails each file's first requests, as a dropping network would."""
    handler = type(
        "Flaky",
        (FlakyFiles,),
        {"fail_first": fail_first, "fail_status": fail_status, "retry_after": retry_after, "seen": {}},
    )
    pack = voice_pack(folder, handler=handler)
    pack.RETRY_DELAYS = (0, 0, 0)  # no waiting in tests
    return pack, handler


class VoicePackTest(unittest.TestCase):
    def test_tries_again_after_a_server_error(self):
        pack, handler = flaky_voice_pack(tempfile.mkdtemp(), fail_first=2, fail_status=503)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed(), pack.status().get("error"))
        self.assertEqual(set(handler.seen.values()), {3})  # two failures, then the file, for each

    def test_tries_again_after_a_request_timeout(self):
        pack, handler = flaky_voice_pack(tempfile.mkdtemp(), fail_first=1, fail_status=408)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed(), pack.status().get("error"))
        self.assertEqual(set(handler.seen.values()), {2})

    def test_waits_as_long_as_retry_after_asks(self):
        pack, handler = flaky_voice_pack(tempfile.mkdtemp(), fail_first=1, fail_status=429, retry_after="3")
        waits, main = [], threading.current_thread()

        def sleep(seconds):  # record the download thread's waits; wait_for's own still happen
            if threading.current_thread() is main:
                time_sleep(seconds)
            else:
                waits.append(seconds)

        time_sleep = time.sleep
        with unittest.mock.patch.object(courseapp.time, "sleep", sleep):
            pack.start_download()
            wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed(), pack.status().get("error"))
        self.assertEqual(waits, [3.0] * len(pack.files))  # not the (0, 0, 0) of RETRY_DELAYS

    def test_gives_up_when_retry_after_is_too_long(self):
        pack, handler = flaky_voice_pack(
            tempfile.mkdtemp(), fail_first=1, fail_status=503, retry_after="3600"
        )
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertFalse(pack.installed())
        self.assertIn("503", pack.status()["error"])
        self.assertEqual(max(handler.seen.values()), 1)

    def test_reads_retry_after_as_seconds_or_a_date(self):
        read = courseapp.VoicePack._retry_after
        self.assertEqual(read("7"), 7.0)
        self.assertIsNone(read(None))
        self.assertIsNone(read("soon"))
        self.assertEqual(read("Wed, 21 Oct 2015 07:28:00 GMT"), 0.0)  # a date in the past: no wait
        later = email.utils.formatdate(time.time() + 30, usegmt=True)
        self.assertAlmostEqual(read(later), 30, delta=2)

    def test_gives_up_after_the_last_attempt(self):
        pack, handler = flaky_voice_pack(tempfile.mkdtemp(), fail_first=99, fail_status=503)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertFalse(pack.installed())
        self.assertIn("503", pack.status()["error"])
        self.assertEqual(max(handler.seen.values()), len(pack.RETRY_DELAYS) + 1)

    def test_tries_again_after_a_cut_off_transfer(self):
        handler = type("CutOff", (CutOffFiles,), {"seen": {}})
        pack = voice_pack(tempfile.mkdtemp(), handler=handler)
        pack.RETRY_DELAYS = (0, 0, 0)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed(), pack.status().get("error"))
        self.assertEqual(set(handler.seen.values()), {2})  # cut off once, then the whole file

    def test_a_missing_file_is_not_tried_again(self):
        pack, handler = flaky_voice_pack(tempfile.mkdtemp(), fail_first=99, fail_status=404)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertFalse(pack.installed())
        self.assertEqual(max(handler.seen.values()), 1)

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

    def test_files_already_on_disk_are_checked(self):
        folder = tempfile.mkdtemp()
        pack = voice_pack(folder)
        pack.start_download()
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed())
        damaged = os.path.join(pack.folder, "b.onnx")
        with open(damaged, "wb") as f:
            f.write(b"\0half")  # a different size, so the file is read again
        self.assertFalse(pack.installed())
        with self.assertRaises(courseapp.BadRequest):
            pack.file("b.onnx")
        pack.start_download()  # downloads the damaged file again, and only that one
        wait_for(lambda: not pack.status()["downloading"])
        self.assertTrue(pack.installed())
        self.assertEqual(pack.file("b.onnx")[0], b"\0model")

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
        pidfile.write(8765)
        with open(pidfile.path) as f:
            self.assertEqual(f.read().split(), [str(os.getpid()), "8765"])
        pidfile.clear()
        self.assertFalse(os.path.exists(pidfile.path))

    def test_a_left_over_file_does_not_stop_another_program(self):
        # The course crashed and left its file; the system has since given the process id to
        # another program. Nothing answers on the course's port, so nothing may be stopped.
        other = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            pidfile = courseapp.PidFile(tempfile.mkdtemp())
            with open(pidfile.path, "w") as f:
                f.write(f"{other.pid} {free_port()}")
            self.assertFalse(pidfile.stop_server())
            self.assertIsNone(other.poll())
            self.assertFalse(os.path.exists(pidfile.path))
        finally:
            other.kill()
            other.wait()

    def test_an_old_file_without_a_port_stops_nothing(self):
        pidfile = courseapp.PidFile(tempfile.mkdtemp())
        with open(pidfile.path, "w") as f:
            f.write(str(os.getpid()))
        with unittest.mock.patch.object(courseapp.os, "kill") as kill:
            self.assertFalse(pidfile.stop_server())
        kill.assert_not_called()


class OlderCourseHandler(courseapp.CourseHandler):
    """A course server as versions before December 2026 ran it: no /api/pid."""

    ROUTES = {key: name for key, name in courseapp.CourseHandler.ROUTES.items() if name != "get_pid"}


class StopOlderVersionsTest(unittest.TestCase):
    """Learners install a new version while the old one still runs; "Stop the course" must still work,
    and must never stop a program that isn't the course."""

    def serve(self, handler):
        """A server on a free port, running until the test ends; returns its port."""
        if handler is QuietFiles:
            server = http.server.ThreadingHTTPServer(
                ("127.0.0.1", 0), functools.partial(QuietFiles, directory=tempfile.mkdtemp())
            )
        else:
            server = courseapp.CourseServer(tempfile.mkdtemp(), 0, handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        return server.server_address[1]

    def stop(self, contents, port, kept=False):
        """stop_server(port) with .server.pid holding contents; (result, pids it tried to stop).
        kept: whether the file should still be there afterwards (it couldn't be shown out of date)."""
        pidfile = courseapp.PidFile(tempfile.mkdtemp())
        with open(pidfile.path, "w") as f:
            f.write(contents)
        with unittest.mock.patch.object(courseapp.os, "kill") as kill:
            result = pidfile.stop_server(port)
        self.assertEqual(os.path.exists(pidfile.path), kept)
        return result, [c.args[0] for c in kill.call_args_list]

    def test_what_answers_on_a_port(self):
        self.assertEqual(courseapp.course_at(self.serve(courseapp.CourseHandler)), "current")
        self.assertEqual(courseapp.course_at(self.serve(OlderCourseHandler)), "older")
        self.assertEqual(courseapp.course_at(self.serve(QuietFiles)), "")
        self.assertEqual(courseapp.course_at(free_port()), "")

    def test_old_file_and_older_server_on_the_course_port(self):
        self.assertEqual(self.stop("424242", self.serve(OlderCourseHandler)), (True, [424242]))

    def test_old_file_with_nothing_on_the_port(self):
        self.assertEqual(self.stop("424242", free_port()), (False, []))

    # Something listens on the port but doesn't answer as the course: nothing is stopped, and the file
    # stays, because that could be the course itself, hung or out of reach, and a later --stop may work.
    def test_old_file_with_another_program_on_the_port(self):
        self.assertEqual(self.stop("424242", self.serve(QuietFiles), kept=True), (False, []))

    def test_new_file_with_another_program_on_the_port(self):
        self.assertEqual(self.stop(f"424242 {self.serve(QuietFiles)}", None, kept=True), (False, []))

    def test_new_file_and_a_server_that_never_answers(self):
        port = self.serve_silently()
        self.assertEqual(self.stop(f"424242 {port}", None, kept=True), (False, []))

    def serve_silently(self):
        """A port that accepts connections and never answers; returns the port."""
        listener = socket.socket()
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        self.addCleanup(listener.close)
        return listener.getsockname()[1]

    def test_new_file_and_current_server_with_another_pid(self):
        # The file is left over from a crash; a newer server now runs there with its own pid.
        self.assertEqual(self.stop(f"424242 {self.serve(courseapp.CourseHandler)}", None), (False, []))

    def test_new_file_and_current_server(self):
        port = self.serve(courseapp.CourseHandler)
        self.assertEqual(self.stop(f"{os.getpid()} {port}", None), (True, [os.getpid()]))

    def test_a_proxy_setting_doesnt_hide_the_running_course(self):
        # urllib sends requests through http_proxy, even to 127.0.0.1; here the proxy is a port where
        # nothing listens. urllib keeps its default opener once built, so make it read the setting again.
        port = self.serve(courseapp.CourseHandler)
        dead_proxy = f"http://127.0.0.1:{free_port()}"
        with (
            unittest.mock.patch.dict(os.environ, {"http_proxy": dead_proxy, "HTTP_PROXY": dead_proxy}),
            unittest.mock.patch.object(urllib.request, "_opener", None),
        ):
            self.assertEqual(courseapp.course_at(port), "current")
            self.assertEqual(self.stop(f"{os.getpid()} {port}", None), (True, [os.getpid()]))

    def run_start(self, port, argv):
        """start.main(argv) with this test's port and an empty course folder; (exit code, printed)."""
        printed = io.StringIO()
        with (
            unittest.mock.patch.object(start, "PORT", port),
            unittest.mock.patch.object(start, "HERE", tempfile.mkdtemp()),
            unittest.mock.patch.object(start.webbrowser, "open") as browser,
            unittest.mock.patch.object(sys, "stdout", printed),
        ):
            code = start.main(argv)
        return code, printed.getvalue(), browser.called

    def test_busy_port_held_by_an_older_course(self):
        port = self.serve(OlderCourseHandler)
        code, printed, opened = self.run_start(port, [])
        self.assertEqual((code, opened), (0, True))  # opens the running course
        self.assertIn("older version", printed)
        self.assertIn("start.py --stop", printed)
        self.assertEqual(self.run_start(port, ["--no-browser"])[2], False)

    def test_busy_port_held_by_another_program(self):
        code, printed, opened = self.run_start(self.serve(QuietFiles), ["--no-browser"])
        self.assertEqual((code, opened), (1, False))
        self.assertIn("another program", printed)

    def test_stop_points_to_a_copy_started_elsewhere(self):
        code, printed, _ = self.run_start(self.serve(OlderCourseHandler), ["--stop"])
        self.assertEqual(code, 0)
        self.assertIn("another folder", printed)


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class LocalTATest(unittest.TestCase):
    def test_ollama_address(self):
        for given, wanted in [
            ("", "http://127.0.0.1:11434"),
            ("0.0.0.0", "http://127.0.0.1:11434"),
            ("0.0.0.0:11434", "http://127.0.0.1:11434"),
            ("localhost:9999", "http://localhost:9999"),
            ("gpu-box", "http://gpu-box:11434"),
            ("http://gpu-box", "http://gpu-box:80"),
            ("https://ollama.example/api/", "https://ollama.example:443/api"),
            ("[::1]:11434", "http://[::1]:11434"),
        ]:
            self.assertEqual(courseapp.ollama_url(given), wanted, given)

    def status_with(self, environ, models):
        reply = unittest.mock.MagicMock()
        reply.__enter__.return_value = io.BytesIO(
            json.dumps({"models": [{"name": m} for m in models]}).encode()
        )
        with unittest.mock.patch.object(courseapp, "_open", return_value=reply):
            return courseapp.LocalTA(environ).status()

    def test_model_choice(self):
        installed = ["qwen2.5-coder:14b", "llama3.1:8b"]
        # A name without a tag picks the installed variant, not ":latest" (which isn't installed).
        self.assertEqual(
            self.status_with({"COURSE_TA_MODEL": "qwen2.5-coder"}, installed)["model"], "qwen2.5-coder:14b"
        )
        self.assertEqual(
            self.status_with({"COURSE_TA_MODEL": "llama3.1:8b"}, installed)["model"], "llama3.1:8b"
        )
        missing = self.status_with({"COURSE_TA_MODEL": "gemma3"}, installed)
        self.assertEqual((missing["ok"], missing["reason"]), (False, "model_missing"))
        self.assertEqual(self.status_with({}, installed)["model"], "qwen2.5-coder:14b")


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
