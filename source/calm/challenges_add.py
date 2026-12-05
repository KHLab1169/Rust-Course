"""Add the weekly chapter challenges to a course page (idempotent).
usage: python3 challenges_add.py py|rs page.html
Python: specs/b8_challenges.py in /home/claude/work (or the repo's source/ folder).
Rust:   specs/rs_challenges.py in /home/claude/work-rs (or the repo's source/ folder)."""
import importlib.util, json, os, re, sys

T = '<script type="application/json" id="pycc-content">'


def load(path, name):
    sp = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(sp)
    sp.loader.exec_module(m)
    return m


def content(s):
    a = s.index(T) + len(T)
    b = s.index("</script>", a)
    return a, b, json.loads(s[a:b])


def py(path, root):
    for name in ("b8_challenges", "b9_refactor"):
        f = os.path.join(root, "specs", name + ".py")
        if os.path.exists(f):
            py_one(path, load(f, name))


def py_one(path, m):
    s = open(path, encoding="utf-8").read()
    a, b, c = content(s)
    for eid, meta in m.META.items():
        c["lessons"][meta["lesson"]]["exercises"][eid] = {"hints": meta["hints"], "lang": "python",
                                                          "solution": m.SOLUTIONS[eid], "explain": meta["explain"]}
        old = c["grade"].get(eid) or {}
        c["grade"][eid] = dict(m.SPECS[eid], **{k: old[k] for k in ("bug", "bugLine", "mutants") if k in old})
    s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
    mm = re.search(r"var PRACTICE=(.*?);\n(?=function L\()", s, flags=re.S)
    P = json.loads(mm.group(1))
    for eid, meta in m.META.items():
        rows = P.setdefault(meta["lesson"], [])
        rows[:] = [r for r in rows if len(r) < 3 or r[2] != eid] + [[meta["title"], meta["prompt"], eid]]
    s = s[:mm.start(1)] + json.dumps(P, ensure_ascii=False).replace("</", "<\\/") + s[mm.end(1):]
    open(path, "w", encoding="utf-8").write(s)
    print("py: added", ", ".join(m.META))


def rs(path, root):
    sys.path.insert(0, root)
    import rspec, rsgrade  # noqa: E402
    for name in ("rs_challenges", "rs_refactor"):
        f = os.path.join(root, "specs", name + ".py")
        if os.path.exists(f):
            load(f, name)
    EX = [e for e in rspec.EXERCISES if e["eid"][-1] in "xr" and e["title"].startswith(("Weekly challenge", "Refactor"))]
    s = open(path, encoding="utf-8").read()
    a, b, c = content(s)
    for e in EX:
        c["lessons"][e["lesson"]]["exercises"][e["eid"]] = {"lang": "rust", "hints": e["hints"],
                                                            "solution": e["solution"].rstrip("\n"), "explain": e["explain"]}
        gs = dict(e["spec"]); gs["tests"] = rsgrade.test_module(gs)
        old = c["grade"].get(e["eid"]) or {}
        gs.update({k: old[k] for k in ("bug", "bugLine", "mutants") if k in old})
        c["grade"][e["eid"]] = gs
    s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
    a = s.index("\nvar M=") + 7
    b = s.index(';\nM.forEach(function(m){m.track="F"')
    M = json.loads(s[a:b])
    for mod in M:
        for it in mod["items"]:
            for e in EX:
                if e["lesson"] == it["id"]:
                    row = {"id": e["eid"], "t": e["title"], "p": e["prompt"]}
                    ids = [x["id"] for x in it["ex"]]
                    if e["eid"] in ids:
                        it["ex"][ids.index(e["eid"])] = row
                    else:
                        it["ex"].append(row)
                        it["min"] += 20
    s = s[:a] + json.dumps(M, ensure_ascii=False, separators=(",", ":")) + s[b:]
    open(path, "w", encoding="utf-8").write(s)
    print("rs: added", ", ".join(e["eid"] for e in EX))


if __name__ == "__main__":
    lang, page = sys.argv[1], sys.argv[2]
    root = sys.argv[3] if len(sys.argv) > 3 else ("/home/claude/work" if lang == "py" else "/home/claude/work-rs")
    (py if lang == "py" else rs)(page, root)
