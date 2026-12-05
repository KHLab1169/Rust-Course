"""Build the buggy versions that "Write the tests" grades against: up to 3 per exercise.
Python: function exercises (main=False) only, since tests call the function. Rust: every graded exercise.
Sources: the planted wrong answers the answer checkers already prove fail, then small mutations of the
model answer that the exercise's own tests catch. Adds grade[eid].mutants = [code, ...] to the page.
usage: python3 mutants_build.py py|rs page.html [specs_dir]"""
import sys, os, json, re, importlib.util, signal, tempfile
course, page = sys.argv[1], sys.argv[2]
SPECS = sys.argv[3] if len(sys.argv) > 3 else ("/home/claude/work/specs" if course == "py" else "/home/claude/work-rs/specs")
T = '<script type="application/json" id="pycc-content">'
s = open(page, encoding="utf-8").read()
a = s.index(T) + len(T); b = s.index("</script>", a)
c = json.loads(s[a:b]); grade = c["grade"]
SOL = {eid: e["solution"] for L in c["lessons"].values() for eid, e in L.get("exercises", {}).items() if e.get("solution")}
WANT = 3
out = {}


def is_refactor(eid):
    g = grade.get(eid) or {}
    return any(c.get("name") == "Cleaned up" or c.get("forbid") for c in g.get("cases", []))



def norm(code):
    return "\n".join(l.rstrip() for l in code.strip().split("\n"))


def add(eid, code):
    if is_refactor(eid):
        return
    lst = out.setdefault(eid, [])
    if len(lst) < WANT and norm(code) != norm(SOL[eid]) and all(norm(code) != norm(x) for x in lst):
        lst.append(code.rstrip("\n") + "\n")


if course == "py":
    ok_ids = {eid for eid, g in grade.items() if g.get("cases") and not g.get("main") and not g.get("partial") and eid in SOL}
    for f in sorted(os.listdir(SPECS)):
        if not f.endswith(".py"):
            continue
        sp = importlib.util.spec_from_file_location("m" + f[:-3], os.path.join(SPECS, f)); m = importlib.util.module_from_spec(sp); sp.loader.exec_module(m)
        for eid, bads in getattr(m, "BAD", {}).items():
            if eid in ok_ids:
                for bad in bads or []:
                    if isinstance(bad, str):
                        add(eid, bad)
    w = open(os.path.join(os.path.dirname(page), "python-course", "py-worker.js")).read() if os.path.exists(os.path.join(os.path.dirname(page), "python-course", "py-worker.js")) else open("/home/claude/work/python-course/py-worker.js").read()
    G = {}
    exec(compile(json.loads(re.search(r'const GRADER = (".*?");\n', w).group(1)), "grader.py", "exec"), G)
    MUT = [(r"<=", "<"), (r">=", ">"), (r"(?<![<>=!])<(?![<=])", "<="), (r"(?<![<>=!-])>(?![>=])", ">="), (r"==", "!="),
           (r"\+ 1\b", ""), (r"- 1\b", ""), (r"\brange\((\w+)\)", r"range(\1 - 1)"), (r"\[1:\]", "[2:]"), (r"\[:-1\]", "[:-2]"),
           (r"\band\b", "or"), (r"\bor\b", "and"), (r" // ", " / "), (r"\.lower\(\)", ""), (r"\.strip\(\)", ""),
           (r"\breverse=True", "reverse=False"), (r"\[0\]", "[1]"), (r"\[-1\]", "[0]"), (r"\+= 1\b", "+= 2"),
           (r"\bTrue\b", "False"), (r"\bFalse\b", "True"), (r"\bmax\(", "min("), (r"\bmin\(", "max("), (r"\bsorted\(", "list("),
           (r" \+ ", " - "), (r" - ", " + "), (r"\bnot ", ""), (r"\bif not\b", "if"), (r", 0\)", ", 1)")]

    def _to(*_):
        raise TimeoutError()
    signal.signal(signal.SIGALRM, _to)
    os.chdir(tempfile.mkdtemp())
    for eid in sorted(ok_ids):
        if len(out.get(eid, [])) >= WANT:
            continue
        g = grade[eid]; lines = SOL[eid].split("\n"); tries = 0
        for pat, rep in MUT:
            if len(out.get(eid, [])) >= WANT or tries > 45:
                break
            for li, ln in enumerate(lines):
                code_part = ln.split("#")[0]
                if not re.search(pat, code_part) or ln.strip().startswith(("def ", "import", "from ", "class ", '"""')):
                    continue
                mut = re.sub(pat, rep, code_part, count=1) + (ln[len(code_part):] if "#" in ln else "")
                if mut == ln:
                    continue
                cand = "\n".join(lines[:li] + [mut] + lines[li + 1:])
                tries += 1
                try:
                    signal.setitimer(signal.ITIMER_REAL, 4, 0.3)
                    res = json.loads(G["grade"](cand, json.dumps({"main": False, "cases": g["cases"]})))
                except BaseException:
                    continue
                finally:
                    signal.setitimer(signal.ITIMER_REAL, 0)
                bad = [r for r in res if not r["ok"]]
                if bad and len(bad) < len(res) and not any(("SyntaxError" in r.get("msg", "") or "IndentationError" in r.get("msg", "")) for r in bad):
                    add(eid, cand)
                    break  # next pattern: spread the mutants over different kinds of bug
                if tries > 45:
                    break
else:
    sys.path.insert(0, os.path.dirname(SPECS))
    import rspec
    for f in sorted(os.listdir(SPECS)):
        if f.startswith(("rs_practice", "rs_challenges")) and f.endswith(".py"):
            sp = importlib.util.spec_from_file_location(f[:-3], os.path.join(SPECS, f)); sp.loader.exec_module(importlib.util.module_from_spec(sp))
    for e in rspec.EXERCISES:
        eid = e["eid"]
        if eid in grade and eid in SOL and not grade[eid].get("mutation"):
            for bad in e.get("bad") or []:
                if isinstance(bad, str):
                    add(eid, bad)
for v in grade.values():
    v.pop("mutants", None)
for eid, lst in out.items():
    if lst:
        grade[eid]["mutants"] = lst
s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
open(page, "w", encoding="utf-8").write(s)
n = [len(v) for v in out.values() if v]
print(f"{course}: buggy versions for {len(n)} exercises ({sum(n)} in all, {sum(1 for x in n if x >= 2)} with 2 or more)")
