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


# ---------- the TA, offline: a local model through Ollama ----------
# The online course asks Claude; the offline app can't reach Claude, so it asks a model running on
# this computer (or on your network) through Ollama instead. Settings, all optional:
#   OLLAMA_HOST      where Ollama listens (default http://127.0.0.1:11434)
#   COURSE_TA_MODEL  which model to use (default: the first good coding model you have pulled)
import urllib.error  # noqa: E402
import urllib.request  # noqa: E402

PREFERRED = ["qwen2.5-coder:14b", "qwen2.5-coder:32b", "qwen3:14b", "qwen2.5-coder:7b", "qwen3:8b",
             "llama3.1:8b", "gemma3:12b", "mistral-nemo"]


def _ollama():
    h = os.environ.get("OLLAMA_HOST", "http://127.0.0.1:11434").rstrip("/")
    return h if h.startswith("http") else "http://" + h


def ta_status():
    try:
        with urllib.request.urlopen(_ollama() + "/api/tags", timeout=3) as r:
            models = [m.get("name", "") for m in json.load(r).get("models", [])]
    except (OSError, ValueError):
        return {"ok": False, "reason": "no_ollama"}
    if not models:
        return {"ok": False, "reason": "no_models"}
    want = os.environ.get("COURSE_TA_MODEL")
    if want:
        return {"ok": want in models or any(m.split(":")[0] == want for m in models), "model": want, "models": models,
                "reason": "" if want in models else "model_missing"}
    pick = next((p for p in PREFERRED for m in models if m == p or m.startswith(p + "-")), None)
    return {"ok": True, "model": pick or models[0], "models": models}


def ta_get(handler):
    return send_json(handler, 200, ta_status())


def ta_post(handler, port):
    if not same_origin(handler, port):
        return send_json(handler, 403, {"error": "forbidden"})
    try:
        n = int(handler.headers.get("Content-Length") or 0)
        req = json.loads(handler.rfile.read(min(n, 2 * 1024 * 1024)) or b"{}")
        msgs = req.get("messages")
        if isinstance(msgs, str):
            msgs = [{"role": "user", "content": msgs}]
        if not isinstance(msgs, list) or not msgs:
            return send_json(handler, 400, {"error": "bad request"})
        msgs = [{"role": m.get("role", "user"), "content": str(m.get("content", ""))} for m in msgs if isinstance(m, dict)]
    except (ValueError, OSError):
        return send_json(handler, 400, {"error": "bad request"})
    st = ta_status()
    if not st.get("ok"):
        return send_json(handler, 503, {"error": st.get("reason", "unavailable")})
    body = {"model": st["model"], "messages": msgs, "stream": False, "options": {"temperature": 0.3}}
    if req.get("json"):
        body["format"] = "json"
    try:
        r = urllib.request.urlopen(urllib.request.Request(_ollama() + "/api/chat", data=json.dumps(body).encode(),
                                                          headers={"Content-Type": "application/json"}), timeout=600)
        out = json.load(r)
    except urllib.error.HTTPError as e:
        return send_json(handler, 502, {"error": "ollama said: " + e.read().decode("utf-8", "replace")[:300]})
    except (OSError, ValueError) as e:
        return send_json(handler, 502, {"error": "couldn't reach Ollama: " + str(e)[:200]})
    return send_json(handler, 200, {"text": (out.get("message") or {}).get("content", ""), "model": st["model"]})
