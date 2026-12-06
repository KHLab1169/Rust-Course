"""Print the matching lines for each finding of dep_audit.py.  usage: dep_show.py page.html py|rs findings.json"""

import json
import re
import sys

page, course, fj = sys.argv[1:4]
sys.argv = ["dep_audit.py", page, course]
src = (
    open(
        __import__("os").path.join(
            __import__("os").path.dirname(__import__("os").path.abspath(__file__)), "dep_audit.py"
        )
    )
    .read()
    .split("\nrows = []")[0]
)
g = {"__name__": "x"}
exec(src, g)
TABLE, items, strip_code, fstring_keep = g["TABLE"], g["items"], g["strip_code"], g["fstring_keep"]
want = {}
for r in json.load(open(fj)):
    want.setdefault((r["lesson"], r["item"]), set()).add(r["concept"])
for _k, lid, kind, code in items():
    if (lid, kind) not in want:
        continue
    lines = []
    for name in want[(lid, kind)]:
        crx = TABLE[name][0]
        for raw, pl, kf in zip(
            code.split("\n"), strip_code(code).split("\n"), fstring_keep(code).split("\n"), strict=False
        ):
            if re.search(crx, kf if name in ("f-strings", "format specs") else pl):
                lines.append(f"      [{name}] {raw.strip()[:110]}")
    print(f"{lid} {kind}")
    print("\n".join(dict.fromkeys(lines)))
    want.pop((lid, kind))
