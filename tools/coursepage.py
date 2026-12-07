"""Read a built course page: its content block and its lesson lists (Track 1, 2 and 3)."""

import json
import pathlib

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


def load_data(name: str):
    """page/data/<name>.json"""
    return json.loads((ROOT / "page" / "data" / f"{name}.json").read_text(encoding="utf-8"))


def save_data(name: str, obj) -> None:
    (ROOT / "page" / "data" / f"{name}.json").write_text(
        json.dumps(obj, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
    )
