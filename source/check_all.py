"""One-command check of the Rust course, run locally or by GitHub Actions.

  python3 source/check_all.py

1. Every autograded exercise in specs/: the model answer passes, every planted wrong answer
   fails, the starter compiles, and Clippy has nothing to say about the model answer
   (the same checks as rs_harness.py, needs rustc and clippy).
2. index.html matches the specs: the page's model answers and tests are the ones checked above.
3. The page hangs together: lessons, exercises, grader specs and animations point at things that exist.
Exit code 1 on problems.
"""
import importlib.util, json, os, re, subprocess, sys, glob
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = os.path.join(ROOT, "source")
sys.path.insert(0, HERE)
import rspec  # noqa: E402
import rs_harness  # noqa: E402
import rsgrade  # noqa: E402

problems = []


def page():
    s = open(os.path.join(ROOT, "index.html"), encoding="utf-8").read()
    t = '<script type="application/json" id="pycc-content">'
    a = s.index(t) + len(t)
    return s, json.loads(s[a:s.index("</script>", a)])


def lessons_in_page(s):
    a = s.index("\nvar M=")
    end = s.index("\n", s.index("\nvar MPF=") + 1)
    js = s[a:end] + "\nprocess.stdout.write(JSON.stringify([].concat(M,MA,MPF).map(function(m){return m.items.map(function(i){return [i.id,i.ex.map(function(e){return e.id;})];});})));"
    out = subprocess.run(["node"], input=js, capture_output=True, text=True, check=True).stdout
    ids, exs = set(), {}
    for mod in json.loads(out):
        for iid, ex in mod:
            ids.add(iid)
            for e in ex:
                exs[e] = iid
    return ids, exs


def main():
    if not rsgrade.tool("rustc"):
        print("rustc is not installed: install Rust from https://rustup.rs first.")
        sys.exit(2)
    for p in sorted(glob.glob(os.path.join(HERE, "specs", "rs_*.py"))):
        rs_harness.load(p)
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        for eid, n, msgs in pool.map(rs_harness.check, rspec.EXERCISES):
            problems.extend(f"{eid}: {m}" for m in msgs)
    print(f"specs: {len(rspec.EXERCISES)} autograded exercises compiled and tested")
    s, c = page()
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
    ids, exs = lessons_in_page(s)
    for eid in c["grade"]:
        if eid not in exs:
            problems.append(f"{eid}: grader spec for an exercise that is not in any lesson")
    for lid in re.findall(r'ANIM\.def\("([^"]+)"', s):
        if lid not in ids:
            problems.append(f"animation for unknown lesson {lid}")
    for marker in ("ANIM-JS:BEGIN", "SKEL:BEGIN", "DISK:BEGIN", "RSRUN:BEGIN", "FIGURE:BEGIN"):
        if s.count(marker) != 1:
            problems.append(f"{marker} appears {s.count(marker)} times (expected once)")
    print(f"page: {len(ids)} lessons, {len(exs)} exercises, {len(c['grade'])} graded")
    if problems:
        print("\nPROBLEMS")
        for p in problems:
            print(" -", p)
        sys.exit(1)
    print("ALL GOOD")


if __name__ == "__main__":
    main()
