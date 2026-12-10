"""Check the natural voice for real: download every file VoicePack lists, verify the fingerprints,
then have a browser read a lesson with it.

    uv run python -m tools.voice_check            # needs internet, Node and Playwright

CI runs it because the voice's download addresses and fingerprints can only be checked online.
"""

import os
import subprocess
import sys
import tempfile
import threading
import time

from . import coursepage

ROOT = coursepage.ROOT
# courseapp.py sits at the repository root, where start.py and learners' double-clicks use it.
courseapp = coursepage.load_module(ROOT / "courseapp.py")

PORT = 8799


def main() -> int:
    folder = tempfile.mkdtemp(prefix="course-voice-check-")
    pack = courseapp.VoicePack(folder)
    pack.start_download()
    while pack.status()["downloading"]:
        time.sleep(0.5)
    if not pack.installed():
        print("voice download failed:", pack.status().get("error"))
        return 1
    print(f"downloaded and verified {len(pack.files)} files into {folder}")

    server = courseapp.CourseServer(str(ROOT), PORT)
    server.voicepack = pack
    threading.Thread(target=server.serve_forever, daemon=True).start()
    lesson = os.environ.get("VOICE_CHECK_LESSON", "1.2")
    result = subprocess.run(
        ["node", str(ROOT / "tools" / "voice_smoke.js"), f"http://127.0.0.1:{PORT}/index.html", lesson]
    )
    server.shutdown()
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
