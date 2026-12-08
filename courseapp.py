"""The local server behind the offline course apps (start.py uses it).

Pieces, each a small class:

- ProgressStore  the learner's progress in my-progress.json, with the previous copy kept as a backup
- PidFile        remembers the server's process id, so "Stop the course" works without a window
- LocalTA        the offline teaching assistant: a model on this computer, reached through Ollama
- LocalVoice     a natural reading voice for Listen, if Piper is installed on this computer
- CourseHandler  answers the page's few JSON requests (/api/...) and serves every other file
- CourseServer   ties them together for one course folder and port

Only the standard library is used on purpose: learners start the course by double-clicking a file,
so there is nothing to install first. The same file is used by the Python and Rust courses; the Rust
course's start.py adds its compile endpoints by subclassing CourseHandler.
"""

from __future__ import annotations

import glob
import http.server
import json
import os
import shutil
import signal
import subprocess
import tempfile
import threading
import urllib.error
import urllib.request
import webbrowser

MAX_PROGRESS_BYTES = 8 * 1024 * 1024
MAX_TA_REQUEST_BYTES = 2 * 1024 * 1024
MAX_SPEAK_CHARS = 2000


class BadRequest(Exception):
    """A request the server refuses; carries the HTTP status to send back."""

    def __init__(self, status: int, message: str):
        super().__init__(message)
        self.status = status


class ProgressStore:
    """my-progress.json in the course folder. The page sends the whole state each time it saves."""

    def __init__(self, folder: str):
        self.path = os.path.join(folder, "my-progress.json")
        self.backup_path = os.path.join(folder, "my-progress.bak.json")

    def load(self) -> dict:
        """{"data": saved state or None}, plus a warning if the file exists but can't be read."""
        try:
            with open(self.path, encoding="utf-8") as f:
                return {"data": json.load(f)}
        except FileNotFoundError:
            return {"data": None}
        except (ValueError, OSError):
            return {"data": None, "warning": "my-progress.json could not be read"}

    def save(self, data: dict) -> None:
        # Write to a temporary file first and swap it in, so a crash mid-write never leaves a
        # half-written progress file. The old copy becomes the backup.
        tmp = self.path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False)
        if os.path.exists(self.path):
            try:
                os.replace(self.path, self.backup_path)
            except OSError:
                pass  # no backup this time; the new progress still gets saved
        os.replace(tmp, self.path)


class PidFile:
    """.server.pid in the course folder. Started from the app menu, the server has no window to
    close, so "Stop the course" (start.py --stop) reads the process id from here."""

    def __init__(self, folder: str):
        self.path = os.path.join(folder, ".server.pid")

    def write(self) -> None:
        try:
            with open(self.path, "w") as f:
                f.write(str(os.getpid()))
        except OSError:
            pass  # a read-only folder only means --stop won't work; the course still runs

    def clear(self) -> None:
        try:
            os.remove(self.path)
        except OSError:
            pass

    def stop_server(self) -> bool:
        """Stop the server this file names. True if there was one to stop."""
        try:
            with open(self.path) as f:
                pid = int(f.read().strip())
            os.kill(pid, signal.SIGTERM)
            stopped = True
        except (OSError, ValueError):
            stopped = False
        self.clear()
        return stopped


class LocalTA:
    """The teaching assistant for the offline app.

    The online course asks Claude; the offline app can't reach Claude, so it asks a model running on
    this computer (or on your network) through Ollama instead. Settings, both optional:
      OLLAMA_HOST      where Ollama listens (default http://127.0.0.1:11434)
      COURSE_TA_MODEL  which model to use (default: the first model in PREFERRED that you have)
    """

    PREFERRED = [
        "qwen2.5-coder:14b",
        "qwen2.5-coder:32b",
        "qwen3:14b",
        "qwen2.5-coder:7b",
        "qwen3:8b",
        "llama3.1:8b",
        "gemma3:12b",
        "mistral-nemo",
    ]

    def __init__(self, environ=os.environ):
        host = environ.get("OLLAMA_HOST", "http://127.0.0.1:11434").rstrip("/")
        self.ollama_url = host if host.startswith("http") else "http://" + host
        self.wanted_model = environ.get("COURSE_TA_MODEL")

    def status(self) -> dict:
        """Whether a model is ready: {"ok", "model", "models"} or {"ok": False, "reason"}."""
        try:
            with urllib.request.urlopen(self.ollama_url + "/api/tags", timeout=3) as reply:
                models = [m.get("name", "") for m in json.load(reply).get("models", [])]
        except (OSError, ValueError):
            return {"ok": False, "reason": "no_ollama"}
        if not models:
            return {"ok": False, "reason": "no_models"}
        if self.wanted_model:
            found = self.wanted_model in models
            return {
                "ok": found or any(m.split(":")[0] == self.wanted_model for m in models),
                "model": self.wanted_model,
                "models": models,
                "reason": "" if found else "model_missing",
            }
        # Ollama names variants like "qwen3:8b-q4_K_M"; count those as the model they vary.
        pick = next((p for p in self.PREFERRED for m in models if m == p or m.startswith(p + "-")), None)
        return {"ok": True, "model": pick or models[0], "models": models}

    def chat(self, messages: list, want_json: bool = False) -> dict:
        """Ask the model; {"text", "model"}. Raises BadRequest if Ollama isn't usable."""
        status = self.status()
        if not status.get("ok"):
            raise BadRequest(503, status.get("reason", "unavailable"))
        body = {
            "model": status["model"],
            "messages": messages,
            "stream": False,
            "options": {"temperature": 0.3},
        }
        if want_json:
            body["format"] = "json"
        request = urllib.request.Request(
            self.ollama_url + "/api/chat",
            data=json.dumps(body).encode(),
            headers={"Content-Type": "application/json"},
        )
        try:
            # Local models can be slow on long answers, hence the generous timeout.
            with urllib.request.urlopen(request, timeout=600) as reply:
                answer = json.load(reply)
        except urllib.error.HTTPError as e:
            raise BadRequest(502, "ollama said: " + e.read().decode("utf-8", "replace")[:300]) from None
        except (OSError, ValueError) as e:
            raise BadRequest(502, "couldn't reach Ollama: " + str(e)[:200]) from None
        return {"text": (answer.get("message") or {}).get("content", ""), "model": status["model"]}


class LocalVoice:
    """Reads lesson text aloud with Piper, a neural voice that runs offline on this computer.

    Browsers' own voices on Linux come from espeak-ng and sound robotic; Piper sounds close to a
    person. It's optional: without it, Listen uses the browser's voices as before.

    Where things are looked for (settings are environment variables, both optional):
      COURSE_TTS_PIPER   the piper program; otherwise piper-tts or piper on the PATH
      COURSE_TTS_VOICE   a voice model (.onnx); otherwise the first found in VOICE_DIRS,
                         preferring the voices in PREFERRED
    """

    # ~/.local/bin is where pipx installs it; it's listed explicitly because a course started from
    # the desktop's app menu doesn't get the PATH that a terminal's shell sets up.
    PROGRAMS = ["piper-tts", "piper", "~/.local/bin/piper", "/opt/piper-tts/piper"]
    VOICE_DIRS = [
        "{folder}/voices",
        "~/.local/share/piper-voices",
        "~/.local/share/piper/voices",
        "/usr/share/piper-voices",
        "/opt/piper-tts/voices",
    ]
    PREFERRED = ["en_US-lessac-high", "en_US-ryan-high", "en_US-amy-medium", "en_US-lessac-medium"]

    def __init__(self, folder: str, environ=os.environ):
        self.program = environ.get("COURSE_TTS_PIPER") or next(
            (found for name in self.PROGRAMS if (found := shutil.which(os.path.expanduser(name)))), None
        )
        self.voice = environ.get("COURSE_TTS_VOICE") or self._find_voice(folder)
        # Synthesis keeps a CPU core busy; one at a time is enough for one learner.
        self.busy = threading.Lock()

    def _find_voice(self, folder):
        models = []
        for d in self.VOICE_DIRS:
            d = os.path.expanduser(d.format(folder=folder))
            models += sorted(glob.glob(os.path.join(d, "**", "*.onnx"), recursive=True))
        by_name = {os.path.basename(m)[: -len(".onnx")]: m for m in models}
        english = [m for m in models if os.path.basename(m).startswith("en_")]
        return (
            next((by_name[n] for n in self.PREFERRED if n in by_name), None)
            or (english or models or [None])[0]
        )

    def status(self) -> dict:
        if not self.program or not shutil.which(self.program):
            return {"ok": False, "reason": "no_piper"}
        # Piper needs the voice's settings file next to the model; without it, it stops at once.
        if not self.voice or not os.path.isfile(self.voice) or not os.path.isfile(self.voice + ".json"):
            return {"ok": False, "reason": "no_voice"}
        return {"ok": True, "voice": os.path.basename(self.voice)[: -len(".onnx")]}

    def speak(self, text: str) -> bytes:
        """The text read aloud, as WAV audio. Raises BadRequest if Piper isn't usable."""
        status = self.status()
        if not status["ok"]:
            raise BadRequest(503, status["reason"])
        with self.busy, tempfile.TemporaryDirectory(prefix="course-voice-") as tmp:
            wav = os.path.join(tmp, "speech.wav")
            # The text goes in on stdin, never on the command line, and no shell is involved.
            # Only -m and -f are used: both Piper versions (the original and piper1) accept them.
            try:
                done = subprocess.run(
                    [self.program, "-m", self.voice, "-f", wav],
                    input=text.encode("utf-8"),
                    capture_output=True,
                    timeout=60,
                )
            except (OSError, subprocess.TimeoutExpired) as e:
                raise BadRequest(502, "piper didn't run: " + str(e)[:200]) from None
            if done.returncode != 0 or not os.path.isfile(wav):
                raise BadRequest(502, "piper failed: " + done.stderr.decode("utf-8", "replace")[-300:])
            with open(wav, "rb") as f:
                return f.read()


def chat_messages(request) -> list:
    """The messages of a TA request, as [{"role", "content"}]; a plain string counts as one message."""
    messages = request.get("messages") if isinstance(request, dict) else None
    if isinstance(messages, str):
        messages = [{"role": "user", "content": messages}]
    if not isinstance(messages, list) or not messages:
        raise BadRequest(400, "bad request")
    return [
        {"role": m.get("role", "user"), "content": str(m.get("content", ""))}
        for m in messages
        if isinstance(m, dict)
    ]


class CourseHandler(http.server.SimpleHTTPRequestHandler):
    """Serves the course folder, plus the JSON endpoints in ROUTES.

    A route names a method that returns (status, object) or raises BadRequest; route() sends the
    JSON reply. Subclasses add routes with ROUTES = {**CourseHandler.ROUTES, ...}.
    """

    server: CourseServer

    ROUTES = {
        ("GET", "/api/progress"): "get_progress",
        ("POST", "/api/progress"): "post_progress",
        ("GET", "/api/ta"): "get_ta",
        ("POST", "/api/ta"): "post_ta",
        ("GET", "/api/speak"): "get_speak",
        ("POST", "/api/speak"): "post_speak",
    }

    # Python's defaults miss or vary on these depending on the system, and browsers refuse to run
    # WebAssembly or JavaScript modules served with the wrong type.
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".json": "application/json",
    }

    def __init__(self, request, client_address, server):
        super().__init__(request, client_address, server, directory=server.folder)

    def log_message(self, *args):
        pass  # keep the learner's terminal window quiet

    def do_GET(self):
        if not self.route("GET"):
            super().do_GET()  # a file from the course folder

    def do_POST(self):
        if not self.route("POST"):
            self.send_json(404, {"error": "not found"})

    def route(self, method: str) -> bool:
        """Answer the request if ROUTES has it; False if it doesn't."""
        name = self.ROUTES.get((method, self.path.split("?")[0]))
        if name is None:
            return False
        try:
            status, reply = getattr(self, name)()
        except BadRequest as e:
            status, reply = e.status, {"error": str(e)}
        if isinstance(reply, bytes):
            self.send_bytes(status, reply, "audio/wav")  # the only binary reply so far: speech
        else:
            self.send_json(status, reply)
        return True

    def send_json(self, status: int, reply) -> None:
        self.send_bytes(status, json.dumps(reply).encode("utf-8"), "application/json")

    def send_bytes(self, status: int, body: bytes, content_type: str) -> None:
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def from_course_page(self) -> bool:
        """True if this request comes from the course page itself.

        Any website the learner visits could try to send requests to 127.0.0.1. Browsers always set
        the Origin header on such requests and pages can't fake it, and a JSON content type forces
        the browser to ask first (a CORS preflight), which this server never approves.
        """
        port = self.server.port
        origin_ok = self.headers.get("Origin") in (f"http://127.0.0.1:{port}", f"http://localhost:{port}")
        return origin_ok and (self.headers.get("Content-Type") or "").startswith("application/json")

    def read_json(self, limit: int):
        """The JSON body of a POST from the course page, or BadRequest."""
        if not self.from_course_page():
            raise BadRequest(403, "forbidden")
        try:
            length = int(self.headers.get("Content-Length") or 0)
        except ValueError:
            raise BadRequest(400, "bad request") from None
        if length > limit:
            raise BadRequest(413, "too large")
        try:
            return json.loads(self.rfile.read(length) or b"{}")
        except (ValueError, OSError):
            raise BadRequest(400, "bad request") from None

    # ---- routes
    def get_progress(self):
        return 200, self.server.progress.load()

    def post_progress(self):
        data = self.read_json(MAX_PROGRESS_BYTES)
        if not isinstance(data, dict) or not isinstance(data.get("state"), dict):
            raise BadRequest(400, "bad request")
        self.server.progress.save(data)
        return 200, {"ok": True}

    def get_ta(self):
        return 200, self.server.ta.status()

    def post_ta(self):
        request = self.read_json(MAX_TA_REQUEST_BYTES)
        return 200, self.server.ta.chat(chat_messages(request), want_json=bool(request.get("json")))

    def get_speak(self):
        return 200, self.server.voice.status()

    def post_speak(self):
        request = self.read_json(64 * 1024)
        text = request.get("text") if isinstance(request, dict) else None
        if not isinstance(text, str) or not text.strip():
            raise BadRequest(400, "bad request")
        if len(text) > MAX_SPEAK_CHARS:
            raise BadRequest(413, "too long")
        return 200, self.server.voice.speak(text)


def _raise_keyboard_interrupt(signum, frame):
    raise KeyboardInterrupt


class CourseServer(http.server.ThreadingHTTPServer):
    """One course folder served at http://127.0.0.1:<port>/ (this computer only)."""

    def __init__(self, folder: str, port: int, handler=CourseHandler):
        self.folder = folder
        self.port = port
        self.progress = ProgressStore(folder)
        self.pidfile = PidFile(folder)
        self.ta = LocalTA()
        self.voice = LocalVoice(folder)
        super().__init__(("127.0.0.1", port), handler)  # raises OSError if the port is taken
        self.port = self.server_address[1]  # the real port when 0 asked for any free one (tests)

    @property
    def url(self) -> str:
        return f"http://127.0.0.1:{self.port}/"

    def run(self, open_browser: bool = True) -> None:
        """Serve until Ctrl+C or --stop, opening the course in the browser first if asked."""
        self.pidfile.write()
        # "Stop the course" (start.py --stop) sends SIGTERM; treat it like Ctrl+C, so the pid file is
        # cleaned up and the start script sees a normal exit rather than an error.
        signal.signal(signal.SIGTERM, _raise_keyboard_interrupt)
        if open_browser:
            # A short delay so the server is answering by the time the browser asks.
            threading.Timer(0.8, webbrowser.open, args=(self.url,)).start()
        try:
            self.serve_forever()
        except KeyboardInterrupt:
            print("\nStopped.")
        finally:
            self.pidfile.clear()
            self.server_close()
