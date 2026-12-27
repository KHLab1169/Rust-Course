"""The local server behind the offline course apps (start.py uses it).

Pieces, each a small class:

- ProgressStore  the learner's progress in my-progress.json, with the previous copy kept as a backup
- PidFile        remembers the server's process id, so "Stop the course" works without a window
- LocalTA        the offline teaching assistant: a model on this computer, reached through Ollama
- VoicePack      the natural reading voice for Listen, downloaded on request and run in the page
- CourseHandler  answers the page's few JSON requests (/api/...) and serves every other file
- CourseServer   ties them together for one course folder and port

Only the standard library is used on purpose: learners start the course by double-clicking a file,
so there is nothing to install first. The same file is used by the Python and Rust courses; the Rust
course's start.py adds its compile endpoints by subclassing CourseHandler.
"""

from __future__ import annotations

import email.utils
import hashlib
import http.client
import http.server
import json
import os
import shutil
import signal
import socket
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
import webbrowser
from collections.abc import Mapping
from typing import Any, NoReturn

# What a route method returns: (HTTP status, a JSON-able reply or (bytes, content type)).
Reply = tuple[int, Any]

MAX_PROGRESS_BYTES = 8 * 1024 * 1024
MAX_TA_REQUEST_BYTES = 2 * 1024 * 1024


class BadRequest(Exception):
    """A request the server refuses; carries the HTTP status to send back."""

    def __init__(self, status: int, message: str):
        super().__init__(message)
        self.status = status


class ProgressStore:
    """my-progress.json in the course folder. The page sends the whole state each time it saves."""

    def __init__(self, folder: str) -> None:
        self.folder = folder
        self.path = os.path.join(folder, "my-progress.json")
        self.backup_path = os.path.join(folder, "my-progress.bak.json")
        # The server answers requests on several threads, so two saves can arrive at once (two tabs,
        # or the save on closing a tab). One at a time keeps the file and its backup consistent.
        self.lock = threading.Lock()

    def load(self) -> dict:
        """{"data": saved state or None}, plus a warning if the file exists but can't be read.
        If my-progress.json is missing or damaged, the backup is used instead."""
        with self.lock:
            data, problem = self._read(self.path)
            if data is not None:
                return {"data": data}
            backup, _ = self._read(self.backup_path)
            if backup is not None:
                return {
                    "data": backup,
                    "warning": "my-progress.json was missing or damaged; loaded the backup",
                }
            if problem:
                return {"data": None, "warning": "my-progress.json could not be read"}
            return {"data": None}

    @staticmethod
    def _read(path: str) -> tuple[Any, bool]:
        """(data, problem): data is None if the file is missing (problem False) or unreadable (True)."""
        try:
            with open(path, encoding="utf-8") as f:
                return json.load(f), False
        except FileNotFoundError:
            return None, False
        except (ValueError, OSError):
            return None, True

    def save(self, data: dict) -> None:
        # Write to a temporary file of its own first and swap it in, so a crash mid-write never leaves
        # a half-written progress file. The old copy is copied (not moved) to the backup first, so
        # my-progress.json exists at every moment.
        with self.lock:
            text = json.dumps(data, ensure_ascii=False)
            try:
                body = text.encode("utf-8")
            except UnicodeEncodeError:
                # A lone half of a surrogate pair (JavaScript strings can hold one, for example an emoji
                # cut in two) has no UTF-8 form. Escaped as \uXXXX it is still valid JSON that loads back.
                body = json.dumps(data).encode("ascii")
            fd, tmp = tempfile.mkstemp(prefix="my-progress.", suffix=".tmp", dir=self.folder)
            try:
                with os.fdopen(fd, "wb") as f:
                    f.write(body)
                if os.path.exists(self.path):
                    try:
                        shutil.copyfile(self.path, self.backup_path)
                    except OSError:
                        pass  # no backup this time; the new progress still gets saved
                os.replace(tmp, self.path)
            finally:
                if os.path.exists(tmp):
                    os.remove(tmp)


class PidFile:
    """.server.pid in the course folder. Started from the app menu, the server has no window to
    close, so "Stop the course" (start.py --stop) reads the process id from here."""

    def __init__(self, folder: str) -> None:
        self.path = os.path.join(folder, ".server.pid")

    def write(self, port: int) -> None:
        """Remember "<process id> <port>"; the port lets --stop check who it is talking to."""
        try:
            with open(self.path, "w") as f:
                f.write(f"{os.getpid()} {port}")
        except OSError:
            pass  # a read-only folder only means --stop won't work; the course still runs

    def clear(self) -> None:
        try:
            os.remove(self.path)
        except OSError:
            pass

    def stop_server(self, port: int | None = None) -> bool:
        """Stop the server this file names. True if there was one to stop.

        The file can outlive its server (a crash, a power cut), and the system may since have given
        that process id to another program. So the server is checked before it is stopped:
        - "<pid> <port>" (this version): the server on that port must report the same process id.
        - "<pid>" (versions before December 2026, whose servers can't report their process id): the
          course's own port, passed in by start.py, must be answered by a course server. Learners
          often install a new version while the old one is still running, and it must still stop.
        """
        try:
            with open(self.path) as f:
                numbers = [int(x) for x in f.read().split()]
        except (OSError, ValueError):
            numbers = []
        if len(numbers) == 2:
            pid, port = numbers
        elif len(numbers) == 1 and port:
            pid = numbers[0]
        else:
            self.clear()  # unreadable, or no port to check: it can't help stop anything
            return False
        reported = course_server_pid(port)
        if reported is not None:
            ours = reported == pid
        else:
            ours = len(numbers) == 1 and course_at(port) == "older"
        if not ours:
            # Forget the file only when it is certainly out of date: another course server answers on
            # its port, or nothing listens there at all. Something that listens but doesn't answer as
            # the course may be the course itself, hung or out of reach, so keep the file: the next
            # --stop can try again.
            if reported is not None or not listening(port):
                self.clear()
            return False
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            self.clear()  # it stopped by itself just now
            return False
        except OSError:
            return False  # still running (not allowed to stop it, for example): keep the file
        self.clear()
        return True


# urllib sends every request through http_proxy / https_proxy when they are set, even one to this
# computer, and the proxy can't reach a server that only listens on 127.0.0.1. Requests to this
# computer go through an opener with no proxies; requests elsewhere (the voice download, an Ollama
# on another machine) still use them.
_DIRECT = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def _open(url_or_request: str | urllib.request.Request, timeout: float) -> Any:
    """urllib.request.urlopen, but without a proxy when the address is this computer."""
    url = url_or_request.full_url if isinstance(url_or_request, urllib.request.Request) else url_or_request
    host = urllib.parse.urlsplit(url).hostname or ""
    if host in ("127.0.0.1", "localhost", "::1"):
        return _DIRECT.open(url_or_request, timeout=timeout)
    return urllib.request.urlopen(url_or_request, timeout=timeout)


def _ask_course(port: int, path: str) -> dict | None:
    """The JSON object a server at 127.0.0.1:port gives for path, or None (nothing there, an error,
    or not JSON)."""
    try:
        with _open(f"http://127.0.0.1:{port}{path}", timeout=3) as reply:
            data = json.load(reply)
    except (OSError, ValueError):
        return None
    return data if isinstance(data, dict) else None


def listening(port: int) -> bool:
    """Whether anything accepts connections on 127.0.0.1:port."""
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=1):
            return True
    except OSError:
        return False


def course_server_pid(port: int) -> int | None:
    """The process id the course server on this port reports, or None (no server, an older version
    that can't tell, or another program)."""
    pid = (_ask_course(port, "/api/pid") or {}).get("pid")
    return pid if isinstance(pid, int) else None


def course_at(port: int) -> str:
    """What answers on 127.0.0.1:port: "current" (a course server of this version or later),
    "older" (a course server from before /api/pid existed), or "" (nothing, or another program)."""
    if course_server_pid(port) is not None:
        return "current"
    reply = _ask_course(port, "/api/progress")
    return "older" if reply is not None and "data" in reply else ""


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

    def __init__(self, environ: Mapping[str, str] = os.environ) -> None:
        self.ollama_url = ollama_url(environ.get("OLLAMA_HOST", ""))
        self.wanted_model = environ.get("COURSE_TA_MODEL")

    def status(self) -> dict:
        """Whether a model is ready: {"ok", "model", "models"} or {"ok": False, "reason"}."""
        try:
            with _open(self.ollama_url + "/api/tags", timeout=3) as reply:
                models = [m.get("name", "") for m in json.load(reply).get("models", [])]
        except (OSError, ValueError):
            return {"ok": False, "reason": "no_ollama"}
        if not models:
            return {"ok": False, "reason": "no_models"}
        if self.wanted_model:
            # A name without a tag ("qwen2.5-coder") means the tag Ollama calls "latest", which may not
            # be installed; use an installed variant of it instead ("qwen2.5-coder:14b").
            match = next(
                (m for m in models if m == self.wanted_model),
                next((m for m in models if m.split(":")[0] == self.wanted_model), None),
            )
            if match is None:
                return {"ok": False, "model": self.wanted_model, "models": models, "reason": "model_missing"}
            return {"ok": True, "model": match, "models": models}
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
            with _open(request, timeout=600) as reply:
                answer = json.load(reply)
        except urllib.error.HTTPError as e:
            raise BadRequest(502, "ollama said: " + e.read().decode("utf-8", "replace")[:300]) from None
        except (OSError, ValueError) as e:
            raise BadRequest(502, "couldn't reach Ollama: " + str(e)[:200]) from None
        return {"text": (answer.get("message") or {}).get("content", ""), "model": status["model"]}


def ollama_url(host: str) -> str:
    """The address to reach Ollama at, from OLLAMA_HOST as Ollama itself reads it.

    Ollama fills in what is left out: no scheme means http on port 11434 (an explicit http:// or
    https:// means its usual port, 80 or 443), and 0.0.0.0 (the usual setting for "listen on every
    network") means this computer."""
    host = (host or "127.0.0.1").strip().rstrip("/")
    explicit = "://" in host
    parts = urllib.parse.urlsplit(host if explicit else "http://" + host)
    name = parts.hostname or "127.0.0.1"
    if name == "0.0.0.0":
        name = "127.0.0.1"
    if ":" in name:
        name = f"[{name}]"  # an IPv6 address
    try:
        port = parts.port
    except ValueError:  # not a number
        port = None
    if port is None:
        port = {"http": 80, "https": 443}.get(parts.scheme, 11434) if explicit else 11434
    return f"{parts.scheme}://{name}:{port}{parts.path}"


class VoicePack:
    """The natural reading voice for Listen, downloaded on request and run inside the page.

    Browsers' own voices on Linux come from espeak-ng and sound robotic. Piper, a neural voice,
    sounds close to a person, and it can run in the browser through WebAssembly. Its files are about
    100 MB, so they aren't shipped with the course: the learner presses "Get the natural voice" once,
    this class downloads them from the addresses below, checks each against the SHA-256 fingerprint
    written here (a changed or damaged file is refused), and serves them to the page afterwards.

    The files are kept outside the course folder, so they survive replacing the course with a newer
    download, and both courses share them.
    """

    # (file name, address, SHA-256, size in bytes). The engine files come from their official npm
    # packages, served by jsDelivr; the voice from the Piper project's voice collection.
    NPM = "https://cdn.jsdelivr.net/npm/"
    VOICES = "https://huggingface.co/rhasspy/piper-voices/resolve/main/"
    VOICE = "en_US-kathleen-medium"
    FILES = [
        (
            "ort.wasm.min.js",
            NPM + "onnxruntime-web@1.31.1/dist/ort.wasm.min.js",
            "b8a78c408c40da65fdc8ba0846f7b2948e92a4c6d6b23cc8e4165e428ad95443",
            53796,
        ),
        (
            "ort-wasm-simd-threaded.mjs",
            NPM + "onnxruntime-web@1.31.1/dist/ort-wasm-simd-threaded.mjs",
            "30ed0b5cd1182ede931fea448afb567d4dc705ec957af09f108a2be5f770dac3",
            24738,
        ),
        (
            "ort-wasm-simd-threaded.wasm",
            NPM + "onnxruntime-web@1.31.1/dist/ort-wasm-simd-threaded.wasm",
            "4b884c203b0fa48d057be3332c65513ff85aa3c5bddd6946acc0fab7ecda001d",
            14848852,
        ),
        (
            "piper_phonemize.js",
            NPM + "@diffusionstudio/piper-wasm@1.0.0/build/piper_phonemize.js",
            "fef0c2fc442d24fdef5c7c7cc37d5da2314407640fe11ab1bfe347c723dff19b",
            120714,
        ),
        (
            "piper_phonemize.wasm",
            NPM + "@diffusionstudio/piper-wasm@1.0.0/build/piper_phonemize.wasm",
            "b777cd107a91d2bcc6a1ea46f2c26a662a7407394fe84589198aeaa83dd7a9d6",
            635212,
        ),
        (
            "piper_phonemize.data",
            NPM + "@diffusionstudio/piper-wasm@1.0.0/build/piper_phonemize.data",
            "29f1025eb23a5b5c192cd14a6efbce4509402ff265405072ee6f7d1a09b78f8c",
            18077249,
        ),
        (
            VOICE + ".onnx",
            VOICES + "en/en_US/kathleen/medium/" + VOICE + ".onnx",
            "173115e17ff8efb7aa895a4957fb0bccf7c6d9048d82f8c5821902a68f959cc3",
            None,  # size not known in advance; the fingerprint still decides
        ),
        (
            VOICE + ".onnx.json",
            VOICES + "en/en_US/kathleen/medium/" + VOICE + ".onnx.json",
            "9cb87b28715abfe6d73a70df52283fe29849950ecce74d2c36556db91d93c124",
            None,
        ),
    ]
    TYPES = {
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".wasm": "application/wasm",
        ".json": "application/json",
    }

    def __init__(self, folder: str | None = None, files: list | None = None) -> None:
        self.folder = folder or default_voice_folder()
        self.files = files if files is not None else self.FILES
        self.lock = threading.Lock()
        self.progress: dict | None = None  # while downloading: {"done": bytes, "file": name}
        self.error = ""
        self.checked: dict[
            str, tuple[int, int]
        ] = {}  # path: (size, modification time) when its fingerprint last matched

    def matches(self, name: str, sha256: str) -> bool:
        """True if the file is on disk and matches its fingerprint. Files already there are checked too: a
        download cut short by an old version, a damaged disk or another program could have changed them.
        Each file is read once, and again only when its size or modification time changes."""
        path = os.path.join(self.folder, name)
        try:
            info = os.stat(path)
        except OSError:
            return False
        stamp = (info.st_size, info.st_mtime_ns)
        if self.checked.get(path) == stamp:
            return True
        digest = hashlib.sha256()
        try:
            with open(path, "rb") as f:
                while chunk := f.read(1024 * 1024):
                    digest.update(chunk)
        except OSError:
            return False
        if digest.hexdigest() != sha256:
            return False
        self.checked[path] = stamp
        return True

    def installed(self) -> bool:
        return all(self.matches(name, sha256) for name, _url, sha256, _size in self.files)

    def status(self) -> dict:
        reply = {"installed": self.installed(), "voice": self.VOICE, "downloading": self.progress is not None}
        if self.progress:
            reply["progress"] = dict(self.progress)
        if self.error:
            reply["error"] = self.error
        return reply

    def start_download(self) -> None:
        """Download the missing files in the background; status() reports progress."""
        with self.lock:
            if self.progress is not None:
                return
            progress = {"done": 0, "file": ""}
            self.progress, self.error = progress, ""
        threading.Thread(target=self._download_all, args=(progress,), daemon=True).start()

    def _download_all(self, progress: dict) -> None:
        try:
            os.makedirs(self.folder, exist_ok=True)
            for name, url, sha256, _size in self.files:
                path = os.path.join(self.folder, name)
                if not self.matches(name, sha256):
                    progress["file"] = name
                    self._download_with_retries(url, path, sha256, progress)
        except Exception as e:  # report any failure to the page instead of dying silently
            self.error = str(e)[:300]
        finally:
            self.progress = None

    # Seconds to wait before each new attempt when the network fails part-way. A home connection or a
    # CI runner can drop for a moment; one blip shouldn't cost the learner a 100 MB download.
    RETRY_DELAYS = (2, 5, 15)

    # The longest wait a server's Retry-After can ask for. A longer one fails the attempt as usual.
    MAX_RETRY_AFTER = 60

    def _download_with_retries(self, url: str, path: str, sha256: str, progress: dict) -> None:
        """_download, tried again after a network failure, a cut-off transfer, a timeout (408), too
        many requests (429) or a server error (5xx). A Retry-After header on the reply sets the wait.

        A file that doesn't match its fingerprint, or an address that doesn't exist (404), fails at
        once: trying again wouldn't change the answer."""
        delays: tuple[float | None, ...] = (*self.RETRY_DELAYS, None)
        for delay in delays:
            done_before = progress["done"]
            try:
                return self._download(url, path, sha256, progress)
            except urllib.error.HTTPError as e:
                if delay is None or not (e.code >= 500 or e.code in (408, 429)):
                    raise
                asked = self._retry_after(e.headers.get("Retry-After") if e.headers else None)
                if asked is not None:
                    if asked > self.MAX_RETRY_AFTER:
                        raise
                    delay = asked
            except (OSError, http.client.HTTPException):  # URLError, timeouts, resets, TLS errors
                if delay is None:
                    raise
            progress["done"] = done_before  # the failed attempt's bytes were thrown away
            time.sleep(delay)

    @staticmethod
    def _retry_after(value: str | None) -> float | None:
        """Seconds to wait from a Retry-After header: a number of seconds or an HTTP date. None if
        there is no header or it can't be read."""
        if not value:
            return None
        value = value.strip()
        if value.isdigit():
            return float(value)
        try:
            when = email.utils.parsedate_to_datetime(value)
        except (TypeError, ValueError):
            return None
        if when is None or when.tzinfo is None:
            return None
        return max(0.0, when.timestamp() - time.time())

    def _download(self, url: str, path: str, sha256: str, progress: dict) -> None:
        digest = hashlib.sha256()
        tmp = path + ".part"
        try:
            with urllib.request.urlopen(url, timeout=60) as reply, open(tmp, "wb") as out:
                expected = int(reply.headers.get("Content-Length") or -1)
                received = 0
                while chunk := reply.read(256 * 1024):
                    digest.update(chunk)
                    out.write(chunk)
                    received += len(chunk)
                    progress["done"] += len(chunk)
            # A server that closes the connection early just ends the reply: read() returns what came,
            # without an error. Without this check the short file would fail as a wrong fingerprint,
            # which isn't tried again.
            if 0 <= received < expected:
                raise http.client.IncompleteRead(b"", expected - received)
            if digest.hexdigest() != sha256:
                raise ValueError(f"{os.path.basename(path)} didn't match its fingerprint, so it was not used")
            os.replace(tmp, path)
        finally:
            if os.path.exists(tmp):
                os.remove(tmp)

    def remove(self) -> None:
        if self.progress is not None:
            raise BadRequest(409, "still downloading")
        for name, *_ in self.files:
            try:
                os.remove(os.path.join(self.folder, name))
            except FileNotFoundError:
                pass
        self.error = ""

    def file(self, name: str) -> tuple[bytes, str]:
        """(bytes, content type) of one downloaded file, or BadRequest. Only listed names are served."""
        fingerprints = {n: sha256 for n, _url, sha256, _size in self.files}
        if name not in fingerprints:
            raise BadRequest(404, "not found")
        if not self.matches(name, fingerprints[name]):
            raise BadRequest(404, "not downloaded")
        try:
            with open(os.path.join(self.folder, name), "rb") as f:
                data = f.read()
        except OSError:
            raise BadRequest(404, "not downloaded") from None
        return data, self.TYPES.get(os.path.splitext(name)[1], "application/octet-stream")

    @property
    def total_bytes(self) -> int:
        return sum(size or 0 for *_, size in self.files) + 64 * 1024 * 1024  # the voice is about 63 MB


def default_voice_folder() -> str:
    """Where the voice is kept: the usual per-user data folder on each system."""
    if os.name == "nt":
        base = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~\\AppData\\Local")
    elif sys.platform == "darwin":
        base = os.path.expanduser("~/Library/Application Support")
    else:
        base = os.environ.get("XDG_DATA_HOME") or os.path.expanduser("~/.local/share")
    return os.path.join(base, "course-voice")


def chat_messages(request: Any) -> list:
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
    sending_file = False  # True once this request is being answered with a file (one request per handler)

    ROUTES = {
        ("GET", "/api/progress"): "get_progress",
        ("POST", "/api/progress"): "post_progress",
        ("GET", "/api/ta"): "get_ta",
        ("POST", "/api/ta"): "post_ta",
        ("GET", "/api/voicepack"): "get_voicepack",
        ("POST", "/api/voicepack"): "post_voicepack",
        ("GET", "/api/pid"): "get_pid",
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

    def __init__(self, request: Any, client_address: Any, server: CourseServer) -> None:
        super().__init__(request, client_address, server, directory=server.folder)

    def log_message(self, *args: Any) -> None:
        pass  # keep the learner's terminal window quiet

    def do_GET(self) -> None:
        if self.refuse_foreign_host():
            return
        if not self.route("GET"):
            self.sending_file = True  # from the course folder
            super().do_GET()

    def do_HEAD(self) -> None:
        if not self.refuse_foreign_host():
            self.sending_file = True
            super().do_HEAD()

    def end_headers(self) -> None:
        # Without this, browsers guess how long a file stays fresh and can go on showing the old course
        # after an update. "no-cache" makes them ask each time; an unchanged file costs a short 304 reply.
        if self.sending_file:
            self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def do_POST(self) -> None:
        if self.refuse_foreign_host():
            return
        if not self.route("POST"):
            self.send_json(404, {"error": "not found"})

    def refuse_foreign_host(self) -> bool:
        """Refuse (and return True) unless the request names this server's own address.

        A website can point a name it controls at 127.0.0.1 ("DNS rebinding"); the browser then treats
        this server as part of that website and lets its page read the replies, progress included.
        Such requests still carry the website's name in the Host header, so they are refused here."""
        port = self.server.port
        if self.headers.get("Host") in (f"127.0.0.1:{port}", f"localhost:{port}"):
            return False
        self.send_json(403, {"error": "forbidden"})
        return True

    def route(self, method: str) -> bool:
        """Answer the request if ROUTES has it; False if it doesn't."""
        path = self.path.split("?")[0]
        name = self.ROUTES.get((method, path))
        if name is None and method == "GET" and path.startswith("/voicepack/"):
            name = "get_voicepack_file"
        if name is None:
            return False
        try:
            status, reply = getattr(self, name)()
        except BadRequest as e:
            status, reply = e.status, {"error": str(e)}
        except Exception:
            # Answer instead of dropping the connection, so the page can tell the learner (#46).
            status, reply = 500, {"error": "the course server could not do that"}
        if isinstance(reply, tuple):
            self.send_bytes(status, *reply)  # (bytes, content type): a voice file
        else:
            self.send_json(status, reply)
        return True

    def send_json(self, status: int, reply: Any) -> None:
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

    def read_json(self, limit: int) -> Any:
        """The JSON body of a POST from the course page, or BadRequest."""
        if not self.from_course_page():
            raise BadRequest(403, "forbidden")
        try:
            length = int(self.headers.get("Content-Length") or 0)
        except ValueError:
            raise BadRequest(400, "bad request") from None
        if length < 0:  # read(-1) would wait for the browser to close the connection
            raise BadRequest(400, "bad request")
        if length > limit:
            raise BadRequest(413, "too large")
        try:
            return json.loads(self.rfile.read(length) or b"{}")
        except (ValueError, OSError):
            raise BadRequest(400, "bad request") from None

    # ---- routes
    def get_pid(self) -> Reply:
        """This server's process id, so "Stop the course" can make sure it stops the right one."""
        return 200, {"pid": os.getpid()}

    def get_progress(self) -> Reply:
        return 200, self.server.progress.load()

    def post_progress(self) -> Reply:
        data = self.read_json(MAX_PROGRESS_BYTES)
        if not isinstance(data, dict) or not isinstance(data.get("state"), dict):
            raise BadRequest(400, "bad request")
        try:
            self.server.progress.save(data)
        except OSError as e:
            raise BadRequest(500, f"my-progress.json could not be written: {e.strerror or e}") from None
        return 200, {"ok": True}

    def get_ta(self) -> Reply:
        return 200, self.server.ta.status()

    def post_ta(self) -> Reply:
        request = self.read_json(MAX_TA_REQUEST_BYTES)
        return 200, self.server.ta.chat(chat_messages(request), want_json=bool(request.get("json")))

    def get_voicepack(self) -> Reply:
        return 200, {**self.server.voicepack.status(), "size": self.server.voicepack.total_bytes}

    def post_voicepack(self) -> Reply:
        request = self.read_json(1024)
        action = request.get("action") if isinstance(request, dict) else None
        if action == "download":
            self.server.voicepack.start_download()
        elif action == "remove":
            self.server.voicepack.remove()
        else:
            raise BadRequest(400, "bad request")
        return 200, self.server.voicepack.status()

    def get_voicepack_file(self) -> Reply:
        return 200, self.server.voicepack.file(self.path.split("?")[0].rsplit("/", 1)[-1])


def _raise_keyboard_interrupt(signum: int, frame: Any) -> NoReturn:
    raise KeyboardInterrupt


class CourseServer(http.server.ThreadingHTTPServer):
    """One course folder served at http://127.0.0.1:<port>/ (this computer only)."""

    def __init__(self, folder: str, port: int, handler: type[CourseHandler] = CourseHandler) -> None:
        self.folder = folder
        self.port = port
        self.progress = ProgressStore(folder)
        self.pidfile = PidFile(folder)
        self.ta = LocalTA()
        self.voicepack = VoicePack()
        super().__init__(("127.0.0.1", port), handler)  # raises OSError if the port is taken
        self.port = self.server_address[1]  # the real port when 0 asked for any free one (tests)

    @property
    def url(self) -> str:
        return f"http://127.0.0.1:{self.port}/"

    def page_url(self) -> str:
        """The address to open: it changes with index.html, so a copy that a browser kept from an earlier
        version (before files were sent with Cache-Control) isn't shown instead of the new page."""
        try:
            return f"{self.url}?v={int(os.path.getmtime(os.path.join(self.folder, 'index.html')))}"
        except OSError:
            return self.url

    def run(self, open_browser: bool = True) -> None:
        """Serve until Ctrl+C or --stop, opening the course in the browser first if asked."""
        self.pidfile.write(self.port)
        # "Stop the course" (start.py --stop) sends SIGTERM; treat it like Ctrl+C, so the pid file is
        # cleaned up and the start script sees a normal exit rather than an error.
        signal.signal(signal.SIGTERM, _raise_keyboard_interrupt)
        if open_browser:
            # A short delay so the server is answering by the time the browser asks.
            threading.Timer(0.8, webbrowser.open, args=(self.page_url(),)).start()
        try:
            self.serve_forever()
        except KeyboardInterrupt:
            print("\nStopped.")
        finally:
            self.pidfile.clear()
            self.server_close()
