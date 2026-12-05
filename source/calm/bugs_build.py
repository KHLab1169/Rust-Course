"""Build "find the bug" versions of graded exercises from the planted wrong answers the answer checkers
already prove fail. Writes bugs_<course>.json: {eid: {code, line}} and adds them to the page's grade data.
usage: python3 bugs_build.py py|rs page.html"""
import sys, os, json, difflib, importlib.util, re
course, page = sys.argv[1], sys.argv[2]
T = '<script type="application/json" id="pycc-content">'
s = open(page, encoding="utf-8").read()
a = s.index(T) + len(T); b = s.index("</script>", a)
c = json.loads(s[a:b])
grade = c["grade"]

def sol_of(eid):
    for l in c["lessons"].values():
        if eid in l.get("exercises", {}):
            return l["exercises"][eid]["solution"]

def changed(sol, bad):
    sl, bl = sol.rstrip("\n").split("\n"), bad.rstrip("\n").split("\n")
    sm = difflib.SequenceMatcher(None, sl, bl)
    lines = [j1 + 1 for tag, i1, i2, j1, j2 in sm.get_opcodes() if tag != "equal" for _ in [0]]
    ops = [op for op in sm.get_opcodes() if op[0] != "equal"]
    n = sum(max(i2 - i1, j2 - j1) for _, i1, i2, j1, j2 in ops)
    first = ops[0][3] + 1 if ops else None
    return n, first

out = {}


def is_refactor(eid):
    g = grade.get(eid) or {}
    return any(c.get("name") == "Cleaned up" or c.get("forbid") for c in g.get("cases", []))

if course == "py":
    D = "/home/claude/work/specs"
    for f in sorted(os.listdir(D)):
        if not f.endswith(".py"): continue
        sp = importlib.util.spec_from_file_location("m" + f[:-3], os.path.join(D, f)); m = importlib.util.module_from_spec(sp); sp.loader.exec_module(m)
        for eid, bads in getattr(m, "BAD", {}).items():
            g = grade.get(eid)
            if not g or g.get("partial") or not g.get("cases") or not bads: continue
            sol = (getattr(m, "SOLUTIONS", {}) or {}).get(eid) or sol_of(eid)
            if not sol: continue
            best = None
            for bad in bads:
                if not isinstance(bad, str) or bad.strip() == sol.strip(): continue
                n, line = changed(sol, bad)
                if n and n <= 3 and (best is None or n < best[0]): best = (n, line, bad)
            if best: out[eid] = {"code": best[2].rstrip("\n") + "\n", "line": best[1]}
    # the rest: small mutations of the model answer, kept only if the tests catch them
    w = open("/home/claude/work/python-course/py-worker.js").read()
    G = {}
    exec(compile(json.loads(re.search(r'const GRADER = (".*?");\n', w).group(1)), "grader.py", "exec"), G)
    MUT = [(r"<=", "<"), (r">=", ">"), (r"(?<![<>=!])<(?![<=])", "<="), (r"(?<![<>=!-])>(?![>=])", ">="), (r"==", "!="),
           (r"\+ 1\b", ""), (r"- 1\b", ""), (r"\brange\((\w+)\)", r"range(\1 - 1)"), (r"\[1:\]", "[2:]"), (r"\[:-1\]", "[:-2]"),
           (r"\band\b", "or"), (r" // ", " / "), (r"\.lower\(\)", ""), (r"\.strip\(\)", ""), (r"\breverse=True", "reverse=False"),
           (r"\[0\]", "[1]"), (r"\[-1\]", "[0]"), (r" \* 2\b", " * 3"), (r"\+= 1\b", "+= 2"), (r"\bTrue\b", "False"), (r"\breturn (\w+)$", r"return not \1"), (r", ?sep=''", ""), (r"\bmax\(", "min("), (r"\bmin\(", "max("), (r"\bsorted\(", "list("), (r"\.upper\(\)", ".lower()"), (r"\+ ", "- "), (r"\bint\(", "float("), (r"'\\n'", "' '"), (r"\bappend\(", "insert(0, ")]
    import os as _os, tempfile, signal
    def _to(*a): raise TimeoutError()
    signal.signal(signal.SIGALRM, _to)
    cwd = _os.getcwd(); _os.chdir(tempfile.mkdtemp())
    for eid, g in grade.items():
        if eid in out or g.get("partial") or not g.get("cases"): continue
        sol = sol_of(eid)
        if not sol: continue
        lines = sol.split("\n"); found = None; fallback = None
        for pat, rep in MUT:
            for li, ln in enumerate(lines):
                code_part = ln.split("#")[0]
                if not re.search(pat, code_part) or ln.strip().startswith(("def ", "import", "from", "print(f")): continue
                mut = re.sub(pat, rep, code_part, count=1) + (ln[len(code_part):] if "#" in ln else "")
                if mut == ln: continue
                cand = "\n".join(lines[:li] + [mut] + lines[li + 1:])
                try:
                    signal.setitimer(signal.ITIMER_REAL, 4, 0.3)
                    res = json.loads(G["grade"](cand, json.dumps(g)))
                except BaseException:
                    continue
                finally:
                    signal.setitimer(signal.ITIMER_REAL, 0)
                bad = [r for r in res if not r["ok"]]
                if bad and not any(("SyntaxError" in r.get("msg", "") or "IndentationError" in r.get("msg", "")) for r in bad):
                    if len(bad) < len(res):
                        found = {"code": cand.rstrip("\n") + "\n", "line": li + 1}; break
                    if fallback is None: fallback = {"code": cand.rstrip("\n") + "\n", "line": li + 1}
            if found: break
        if found or fallback: out[eid] = found or fallback
    _os.chdir(cwd)
else:
    sys.path.insert(0, "/home/claude/work-rs")
    import rspec
    for f in ("rs_practice1.py", "rs_practice2.py", "rs_practice3.py", "rs_practice4.py", "rs_challenges.py"):
        p = "/home/claude/work-rs/specs/" + f
        sp = importlib.util.spec_from_file_location(f[:-3], p); sp.loader.exec_module(importlib.util.module_from_spec(sp))
    for e in rspec.EXERCISES:
        eid = e["eid"]; g = grade.get(eid)
        if not g: continue
        sol = e["solution"]
        best = None
        for bad in e.get("bad") or []:
            if not isinstance(bad, str) or bad.strip() == sol.strip():
                continue
            n, line = changed(sol, bad)
            if n and n <= 3 and (best is None or n < best[0]):
                best = (n, line, bad)
        if best:
            out[eid] = {"code": best[2].rstrip("\n") + "\n", "line": best[1]}
for v in grade.values():
    v.pop("bug", None); v.pop("bugLine", None)
for eid in [k for k in out if is_refactor(k)]:
    del out[eid]
for eid, v in out.items():
    grade[eid]["bug"] = v["code"]; grade[eid]["bugLine"] = v["line"]
s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
open(page, "w", encoding="utf-8").write(s)
full = [k for k, v in grade.items() if not v.get("partial") and v.get("cases")]
print(f"{course}: bug versions for {len(out)} of {len(full)} graded exercises")
