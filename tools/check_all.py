"""One-command check of the Rust course, run locally or by GitHub Actions.

  uv run python -m tools.check_all

1. Every autograded exercise in specs/: the model answer passes, every planted wrong answer
   fails, the starter compiles, and Clippy has nothing to say about the model answer
   (the same checks as rs_harness.py, needs rustc and clippy).
2. index.html matches the specs: the page's model answers and tests are the ones checked above.
3. The page hangs together: lessons, exercises, grader specs and animations point at things that exist.
Exit code 1 on problems.
"""

import glob
import os
import re
import sys
from concurrent.futures import ThreadPoolExecutor

from . import coursepage, rs_harness, rspec

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = os.path.join(ROOT, "tools")

# rsgrade.py sits at the repository root because the local server (start.py) uses it too.
rsgrade = coursepage.load_module(os.path.join(ROOT, "rsgrade.py"))

problems = []


def page():
    s, c, modules = coursepage.read(os.path.join(ROOT, "index.html"))
    return s, c, modules


def lessons_in_page(modules):
    """Lesson ids, and each exercise id with its lesson."""
    ids, exs = set(), {}
    for mod in modules:
        for item in mod["items"]:
            ids.add(item["id"])
            for e in item["ex"]:
                exs[e["id"]] = item["id"]
    return ids, exs


def main():
    if not rsgrade.tool("rustc"):
        print("rustc is not installed: install Rust from https://rustup.rs first.")
        sys.exit(2)
    for p in sorted(glob.glob(os.path.join(HERE, "specs", "rs_*.py"))):
        rs_harness.load(os.path.basename(p)[:-3])
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        for eid, _n, msgs in pool.map(rs_harness.check, rspec.EXERCISES):
            problems.extend(f"{eid}: {m}" for m in msgs)
    print(f"specs: {len(rspec.EXERCISES)} autograded exercises compiled and tested")
    s, c, modules = page()
    for e in rspec.EXERCISES:
        eid, lid = e["eid"], e["lesson"]
        pe = (c["lessons"].get(lid, {}).get("exercises") or {}).get(eid)
        if not pe:
            problems.append(f"{eid}: in the specs but not in the page")
            continue
        if pe.get("solution", "").rstrip("\n") != e["solution"].rstrip("\n"):
            problems.append(f"{eid}: the page's model answer differs from the spec (re-run the apply script)")
        g = c["grade"].get(eid) or {}
        if [x.get("body") for x in g.get("cases", [])] != [x.get("body") for x in e["spec"]["cases"]]:
            problems.append(f"{eid}: the page's tests differ from the spec")
    ids, exs = lessons_in_page(modules)
    for eid in c["grade"]:
        if eid not in exs:
            problems.append(f"{eid}: grader spec for an exercise that is not in any lesson")
    for lid in re.findall(r'ANIM\.def\("([^"]+)"', s):
        if lid not in ids:
            problems.append(f"animation for unknown lesson {lid}")
    for needle in ("var ANIM", "SKEL:BEGIN", "DISK:BEGIN", "RSRUN:BEGIN", 'id="course-track1"'):
        if s.count(needle) != 1:
            problems.append(f"{needle} appears {s.count(needle)} times in index.html (expected once)")
    print(f"page: {len(ids)} lessons, {len(exs)} exercises, {len(c['grade'])} graded")
    if problems:
        print("\nPROBLEMS")
        for p in problems:
            print(" -", p)
        sys.exit(1)
    print("ALL GOOD")


if __name__ == "__main__":
    main()
