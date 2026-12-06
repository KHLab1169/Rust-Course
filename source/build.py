"""Build the course page from page/ with Jinja2.

    uv run source/build.py

Renders page/template.html.j2 (settings in page/course.json) to build/page.html, the page that is
published online, then writes index.html, the offline copy with fonts and highlight.js stored locally.
For the Python course it also writes py-worker.js, with the grader from page/py/grader.py.
"""

import json
import pathlib
import subprocess
import sys

import jinja2

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "page"


def file(rel: str) -> str:
    """A page/ file, inserted as it is."""
    text = (PAGE / rel).read_text(encoding="utf-8")
    if "</script" in text.lower() or "</style" in text.lower():
        raise ValueError(f"{rel} would end its <script> or <style> block early")
    return text.rstrip("\n")


def data(name: str) -> str:
    """page/data/<name>.json as compact JSON that is safe inside a <script> block."""
    obj = json.loads((PAGE / "data" / f"{name}.json").read_text(encoding="utf-8"))
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")


def render() -> str:
    env = jinja2.Environment(
        loader=jinja2.FileSystemLoader(PAGE),
        autoescape=False,
        keep_trailing_newline=True,
        undefined=jinja2.StrictUndefined,
    )
    course = json.loads((PAGE / "course.json").read_text(encoding="utf-8"))
    return env.get_template("template.html.j2").render(file=file, data=data, course=course)


def worker() -> None:
    """py-worker.js, the web worker that runs Python: page/worker/py-worker.js with the grader inserted."""
    template = (PAGE / "worker" / "py-worker.js").read_text(encoding="utf-8")
    grader = (PAGE / "py" / "grader.py").read_text(encoding="utf-8")
    assert template.count("__GRADER_SOURCE__") == 1
    (ROOT / "py-worker.js").write_text(
        template.replace("__GRADER_SOURCE__", json.dumps(grader)), encoding="utf-8"
    )


def main() -> None:
    if (PAGE / "worker" / "py-worker.js").exists():
        worker()
    out = ROOT / "build" / "page.html"
    out.parent.mkdir(exist_ok=True)
    out.write_text(render(), encoding="utf-8")
    print(f"built {out.relative_to(ROOT)} ({out.stat().st_size // 1024} KB)")
    subprocess.run(
        [sys.executable, str(ROOT / "source" / "vendorize.py"), str(out), str(ROOT / "index.html")],
        check=True,
    )


if __name__ == "__main__":
    main()
