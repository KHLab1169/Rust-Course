"""Build the course page from page/ with Jinja2.

    uv run python -m tools.build

Renders page/template.html.j2 (settings in page/course.json) to build/page.html, the page that is
published online, then writes index.html, the offline copy with fonts and highlight.js stored locally.
For the Python course it also writes py-worker.js, with page/py/grader.py and page/py/pro_notes.py.
"""

import json
import pathlib

import jinja2

from . import coursepage
from .vendorize import vendorize

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "page"


def file(rel: str) -> str:
    """A page/ file, inserted as it is."""
    text = (PAGE / rel).read_text(encoding="utf-8")
    if "</script" in text.lower() or "</style" in text.lower():
        raise ValueError(f"{rel} would end its <script> or <style> block early")
    return text.rstrip("\n")


def script_json(obj) -> str:
    """Compact JSON that is safe inside a <script> block."""
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")


def exercise_count(data: dict) -> int:
    """How many exercises the course has: every exercise listed in Track 1, 2 and 3."""
    tracks = [data[f"track{n}"] for n in (1, 2, 3)]
    return sum(len(item.get("ex", [])) for track in tracks for module in track for item in module["items"])


def course_settings(data: dict) -> dict:
    """page/course.json, with {exercises} in the subtitle replaced by the real count, so the number in
    the page's header can't fall behind the content (it once said 514 when there were 574)."""
    course = json.loads((PAGE / "course.json").read_text(encoding="utf-8"))
    course["subtitle"] = course["subtitle"].replace("{exercises}", str(exercise_count(data)))
    return course


def render() -> str:
    env = jinja2.Environment(
        loader=jinja2.FileSystemLoader(PAGE),
        autoescape=False,
        keep_trailing_newline=True,
        undefined=jinja2.StrictUndefined,
    )
    data = coursepage.load_course()
    return env.get_template("template.html.j2").render(
        file=file, data=lambda name: script_json(data[name]), course=course_settings(data)
    )


def worker() -> None:
    """py-worker.js, the web worker that runs Python: page/worker/py-worker.js with the grader and
    pro_notes inserted."""
    text = (PAGE / "worker" / "py-worker.js").read_text(encoding="utf-8")
    for marker, name in (("__GRADER_SOURCE__", "grader.py"), ("__PRO_NOTES_SOURCE__", "pro_notes.py")):
        assert text.count(marker) == 1
        text = text.replace(marker, json.dumps((PAGE / "py" / name).read_text(encoding="utf-8")))
    (ROOT / "py-worker.js").write_text(text, encoding="utf-8")


def main() -> None:
    if (PAGE / "worker" / "py-worker.js").exists():
        worker()
    out = ROOT / "build" / "page.html"
    out.parent.mkdir(exist_ok=True)
    out.write_text(render(), encoding="utf-8")
    print(f"built {out.relative_to(ROOT)} ({out.stat().st_size // 1024} KB)")
    vendorize(out, ROOT / "index.html")
    # The two pages look alike, and the offline one was once published by mistake.
    print(
        "put online: build/page.html (served there as index.html); index.html here is the offline copy only"
    )


if __name__ == "__main__":
    main()
