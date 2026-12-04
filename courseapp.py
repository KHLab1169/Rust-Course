"""Shared pieces of the offline course apps: progress saved in the course folder, and stopping
a server that was started from the app menu (no window to close).

start.py imports this. Progress lives in my-progress.json next to start.py; the previous copy is
kept as my-progress.bak.json. Only the course page itself may write it.
"""
import json
import os
import signal
import sys

MAX_PROGRESS = 8 * 1024 * 1024


def _paths(here):
    return os.path.join(here, "my-progress.json"), os.path.join(here, "my-progress.bak.json"), os.path.join(here, ".server.pid")


def send_json(handler, code, obj):
    body = json.dumps(obj).encode("utf-8")
    handler.send_response(code)
    handler.send_header("Content-Type", "application/json")
    handler.send_header("Content-Length", str(len(body)))
    handler.send_header("Cache-Control", "no-store")
    handler.end_headers()
    handler.wfile.write(body)


def same_origin(handler, port):
    return handler.headers.get("Origin") in (f"http://127.0.0.1:{port}", f"http://localhost:{port}") and \
        (handler.headers.get("Content-Type") or "").startswith("application/json")


def progress_get(handler, here):
    path = _paths(here)[0]
    try:
        with open(path, encoding="utf-8") as f:
            return send_json(handler, 200, {"data": json.load(f)})
    except FileNotFoundError:
        return send_json(handler, 200, {"data": None})
    except (ValueError, OSError):
        return send_json(handler, 200, {"data": None, "warning": "my-progress.json could not be read"})


def progress_post(handler, here, port):
    if not same_origin(handler, port):
        return send_json(handler, 403, {"error": "forbidden"})
    try:
        n = int(handler.headers.get("Content-Length") or 0)
        if n > MAX_PROGRESS:
            return send_json(handler, 413, {"error": "too large"})
        data = json.loads(handler.rfile.read(n) or b"{}")
        if not isinstance(data, dict) or not isinstance(data.get("state"), dict):
            return send_json(handler, 400, {"error": "bad request"})
    except (ValueError, OSError):
        return send_json(handler, 400, {"error": "bad request"})
    path, bak, _ = _paths(here)
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)
    if os.path.exists(path):
        try:
            os.replace(path, bak)
        except OSError:
            pass
    os.replace(tmp, path)
    return send_json(handler, 200, {"ok": True})


def write_pid(here):
    try:
        with open(_paths(here)[2], "w") as f:
            f.write(str(os.getpid()))
    except OSError:
        pass


def clear_pid(here):
    try:
        os.remove(_paths(here)[2])
    except OSError:
        pass


def stop(here, name):
    """python3 start.py --stop: end a server started from the app menu."""
    pidfile = _paths(here)[2]
    try:
        pid = int(open(pidfile).read().strip())
        os.kill(pid, signal.SIGTERM)
        print(f"{name} stopped.")
    except (OSError, ValueError):
        print(f"{name} doesn't seem to be running.")
    clear_pid(here)
    sys.exit(0)
