"""Read a built course page: its content block and its lesson lists (Track 1, 2 and 3)."""

import importlib.util
import json
import pathlib
import sys

from . import lessons

ROOT = pathlib.Path(__file__).resolve().parent.parent


def json_block(html: str, block_id: str):
    """The JSON inside <script type="application/json" id="block_id">."""
    tag = f'<script type="application/json" id="{block_id}">'
    start = html.index(tag) + len(tag)
    return json.loads(html[start : html.index("</script>", start)])


def read(path=ROOT / "index.html"):
    """(html, content, modules): modules lists Track 1, 2 and 3 in course order, each with its track letter."""
    html = pathlib.Path(path).read_text(encoding="utf-8")
    modules = []
    for name, track in (("track1", "F"), ("track2", "A"), ("track3", "P")):
        for module in json_block(html, f"course-{name}"):
            module["track"] = track
            modules.append(module)
    return html, json_block(html, "pycc-content"), modules


def load_data(name: str, chapters: list[dict] | None = None):
    """page/data/<name>.json together with the lessons kept as folders in lessons/ (see tools/lessons.py).
    chapters: lessons.all_chapters(), from a caller that loads several names."""
    raw = json.loads((ROOT / "page" / "data" / f"{name}.json").read_text(encoding="utf-8"))
    return lessons.assemble(name, raw, chapters)


def load_course() -> dict:
    """{name: load_data(name)} for everything the page holds, reading the lesson folders once."""
    chapters = lessons.all_chapters()
    return {name: load_data(name, chapters) for name in ("content", *lessons.TRACKS, "derived")}


def save_data(name: str, obj) -> None:
    """Write back what load_data() gave, after a tool changed it. Generated data for a lesson folder goes
    into that folder; hand-written content of a lesson folder must be edited in the folder."""
    (ROOT / "page" / "data" / f"{name}.json").write_text(
        json.dumps(lessons.split(name, obj), ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
    )


def load_module(path: str | pathlib.Path):
    """Import a Python file that lives outside the tools package, such as page/py/grader.py.

    Those files stay where they are because something else uses them there: the page runs grader.py
    in the browser, and the Rust course's server imports rsgrade.py from the repository root. This is
    Python's normal import machinery pointed at a file, so the module behaves like any other import.
    """
    path = pathlib.Path(path)
    spec = importlib.util.spec_from_file_location(path.stem, path)
    assert spec is not None and spec.loader is not None, f"{path} can't be imported"
    module = importlib.util.module_from_spec(spec)
    sys.modules[path.stem] = module  # so dataclasses and pickling inside the module can find it
    spec.loader.exec_module(module)
    return module
