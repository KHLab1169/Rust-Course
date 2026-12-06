"""Practice data built from the exercise specs, written into page/data/ (then run source/build.py).

    uv run source/content/practice.py add       # weekly challenges and refactoring exercises from the specs
    uv run source/content/practice.py bugs      # "Find the bug": one planted bug per graded exercise
    uv run source/content/practice.py mutants   # "Write the tests": up to 3 buggy versions per exercise

Every bug comes from a wrong answer the spec checkers already prove fails, or from a small change to the
model answer that the exercise's own tests catch.
"""

import argparse
import difflib
import importlib.util
import json
import os
import re
import signal
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import coursepage  # noqa: E402

ROOT = coursepage.ROOT
SPECS = ROOT / "source" / "specs"
LANG = json.loads((ROOT / "page" / "course.json").read_text(encoding="utf-8"))["language"]
# Spec files that add exercises of their own (the rest refine existing ones).
ADDS = {"py": ["b8_challenges", "b9_refactor"], "rs": ["rs_challenges", "rs_refactor"]}
WANT = 3  # buggy versions per exercise for "Write the tests"

# Small changes to a Python model answer; a change counts as a bug only if the tests catch it.
MUTATIONS = [
    (r"<=", "<"),
    (r">=", ">"),
    (r"(?<![<>=!])<(?![<=])", "<="),
    (r"(?<![<>=!-])>(?![>=])", ">="),
    (r"==", "!="),
    (r"\+ 1\b", ""),
    (r"- 1\b", ""),
    (r"\brange\((\w+)\)", r"range(\1 - 1)"),
    (r"\[1:\]", "[2:]"),
    (r"\[:-1\]", "[:-2]"),
    (r"\band\b", "or"),
    (r"\bor\b", "and"),
    (r" // ", " / "),
    (r"\.lower\(\)", ""),
    (r"\.strip\(\)", ""),
    (r"\breverse=True", "reverse=False"),
    (r"\[0\]", "[1]"),
    (r"\[-1\]", "[0]"),
    (r" \* 2\b", " * 3"),
    (r"\+= 1\b", "+= 2"),
    (r"\bTrue\b", "False"),
    (r"\bFalse\b", "True"),
    (r"\breturn (\w+)$", r"return not \1"),
    (r"\bmax\(", "min("),
    (r"\bmin\(", "max("),
    (r"\bsorted\(", "list("),
    (r"\.upper\(\)", ".lower()"),
    (r" \+ ", " - "),
    (r" - ", " + "),
    (r"\bint\(", "float("),
    (r"\bnot ", ""),
    (r", 0\)", ", 1)"),
    (r"\bappend\(", "insert(0, "),
]


def load_module(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def rust_exercises(names=None):
    """rspec's exercise list after loading the Rust spec files (all of them, or the named ones)."""
    sys.path[:0] = [str(ROOT / "source"), str(ROOT)]
    import rspec

    rspec.EXERCISES.clear()
    for path in sorted(SPECS.glob("rs_*.py")):
        if names is None or path.stem in names:
            load_module(path)
    return list(rspec.EXERCISES)


def solutions(content):
    return {
        eid: e.get("solution") or ""
        for lesson in content["lessons"].values()
        for eid, e in lesson.get("exercises", {}).items()
    }


def is_refactor(spec):
    return any(c.get("name") == "Cleaned up" or c.get("forbid") for c in spec.get("cases", []))


def changed_lines(a, b):
    """(how many lines differ, first changed line in b)"""
    ops = [
        op
        for op in difflib.SequenceMatcher(
            None, a.rstrip("\n").split("\n"), b.rstrip("\n").split("\n")
        ).get_opcodes()
        if op[0] != "equal"
    ]
    return sum(max(i2 - i1, j2 - j1) for _, i1, i2, j1, j2 in ops), (ops[0][3] + 1 if ops else None)


def planted(sol, bads):
    """The planted wrong answers, smallest change first, as (lines changed, first changed line, code)."""
    out = []
    for bad in bads or []:
        if isinstance(bad, str) and bad.strip() != sol.strip():
            n, line = changed_lines(sol, bad)
            if n:
                out.append((n, line, bad.rstrip("\n") + "\n"))
    return sorted(out, key=lambda x: x[0])


def python_grader():
    g = {}
    exec(compile((ROOT / "page" / "py" / "grader.py").read_text(encoding="utf-8"), "grader.py", "exec"), g)

    def timeout(*_):
        raise TimeoutError()

    signal.signal(signal.SIGALRM, timeout)

    def grade(code, spec):
        """Test results, or None if the code hangs or crashes the grader."""
        try:
            signal.setitimer(signal.ITIMER_REAL, 4, 0.3)  # keep interrupting until grading gives up
            return json.loads(g["grade"](code, json.dumps(spec)))
        except BaseException:  # noqa: BLE001 - a hang or crash just means "not a usable bug"
            return None
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)

    return grade


def mutations(sol):
    """Every one-line change of the model answer, in pattern order, as (line number, code)."""
    lines = sol.split("\n")
    for pattern, replacement in MUTATIONS:
        for i, line in enumerate(lines):
            code = line.split("#")[0]
            if not re.search(pattern, code) or line.strip().startswith(
                ("def ", "import", "from ", "class ", '"""', "print(f")
            ):
                continue
            new = re.sub(pattern, replacement, code, count=1) + line[len(code) :]
            if new != line:
                yield pattern, i + 1, "\n".join(lines[:i] + [new] + lines[i + 1 :]).rstrip("\n") + "\n"


def caught(results, partial_only):
    """The tests catch this version (and, if asked, not by failing every test or with a syntax error)."""
    if not results:
        return False
    bad = [r for r in results if not r["ok"]]
    if not bad or any(
        "SyntaxError" in r.get("msg", "") or "IndentationError" in r.get("msg", "") for r in bad
    ):
        return False
    return len(bad) < len(results) or not partial_only


# ---------------------------------------------------------------- add
def cmd_add(content, track1):
    if LANG == "py":
        added = []
        for name in ADDS["py"]:
            m = load_module(SPECS / f"{name}.py")
            for eid, meta in m.META.items():
                lesson = content["lessons"][meta["lesson"]]
                lesson["exercises"][eid] = {
                    "hints": meta["hints"],
                    "lang": "python",
                    "solution": m.SOLUTIONS[eid],
                    "explain": meta["explain"],
                }
                old = content["grade"].get(eid) or {}
                content["grade"][eid] = dict(
                    m.SPECS[eid], **{k: old[k] for k in ("bug", "bugLine", "mutants") if k in old}
                )
                put_row(track1, meta["lesson"], {"id": eid, "t": meta["title"], "p": meta["prompt"]})
                added.append(eid)
    else:
        sys.path[:0] = [str(ROOT / "source"), str(ROOT)]
        import rsgrade

        added = []
        for e in rust_exercises(ADDS["rs"]):
            if not (e["eid"][-1] in "xr" and e["title"].startswith(("Weekly challenge", "Refactor"))):
                continue
            eid = e["eid"]
            content["lessons"][e["lesson"]]["exercises"][eid] = {
                "lang": "rust",
                "hints": e["hints"],
                "solution": e["solution"].rstrip("\n"),
                "explain": e["explain"],
            }
            spec = dict(e["spec"])
            spec["tests"] = rsgrade.test_module(spec)
            old = content["grade"].get(eid) or {}
            spec.update({k: old[k] for k in ("bug", "bugLine", "mutants") if k in old})
            content["grade"][eid] = spec
            put_row(track1, e["lesson"], {"id": eid, "t": e["title"], "p": e["prompt"]})
            added.append(eid)
    print(f"added or updated {len(added)} exercises: {', '.join(added)}")


def put_row(track1, lesson_id, row):
    """Add (or replace) an exercise row in a Track 1 lesson; a new one adds 20 minutes."""
    for module in track1:
        for item in module["items"]:
            if item["id"] == lesson_id:
                ids = [x.get("id") for x in item["ex"]]
                if row["id"] in ids:
                    item["ex"][ids.index(row["id"])] = row
                else:
                    item["ex"].append(row)
                    item["min"] += 20
                return
    raise KeyError(f"lesson {lesson_id} is not in Track 1")


# ---------------------------------------------------------------- bugs
def cmd_bugs(content):
    grade, sols, out = content["grade"], solutions(content), {}
    if LANG == "py":
        for path in sorted(SPECS.glob("*.py")):
            m = load_module(path)
            for eid, bads in getattr(m, "BAD", {}).items():
                g = grade.get(eid)
                if g and not g.get("partial") and g.get("cases") and not is_refactor(g):
                    sol = getattr(m, "SOLUTIONS", {}).get(eid) or sols.get(eid)
                    small = [p for p in planted(sol or "", bads) if p[0] <= 3]
                    if small:
                        out[eid] = {"code": small[0][2], "line": small[0][1]}
        grade_fn = python_grader()
        os.chdir(tempfile.mkdtemp())
        for eid, g in grade.items():
            if eid in out or g.get("partial") or not g.get("cases") or not sols.get(eid) or is_refactor(g):
                continue
            fallback = None
            for _, line, cand in mutations(sols[eid]):
                res = grade_fn(cand, g)
                if caught(res, partial_only=True):
                    out[eid] = {"code": cand, "line": line}
                    break
                if fallback is None and caught(res, partial_only=False):
                    fallback = {"code": cand, "line": line}
            if eid not in out and fallback:
                out[eid] = fallback
    else:
        for e in rust_exercises():
            g = grade.get(e["eid"])
            if g and not is_refactor(g):
                small = [p for p in planted(e["solution"], e.get("bad")) if p[0] <= 3]
                if small:
                    out[e["eid"]] = {"code": small[0][2], "line": small[0][1]}
    for g in grade.values():
        g.pop("bug", None)
        g.pop("bugLine", None)
    for eid, v in out.items():
        grade[eid]["bug"], grade[eid]["bugLine"] = v["code"], v["line"]
    graded = [g for g in grade.values() if not g.get("partial") and g.get("cases")]
    print(f"bug versions for {len(out)} of {len(graded)} graded exercises")


# ---------------------------------------------------------------- mutants
def cmd_mutants(content):
    grade, sols, out = content["grade"], solutions(content), {}

    def add(eid, code):
        lst = out.setdefault(eid, [])
        norm = lambda c: "\n".join(x.rstrip() for x in c.strip().split("\n"))  # noqa: E731
        if len(lst) < WANT and norm(code) != norm(sols[eid]) and all(norm(code) != norm(x) for x in lst):
            lst.append(code)

    if LANG == "py":
        usable = {
            eid
            for eid, g in grade.items()
            if g.get("cases")
            and not g.get("main")
            and not g.get("partial")
            and sols.get(eid)
            and not is_refactor(g)
        }
        for path in sorted(SPECS.glob("*.py")):
            for eid, bads in getattr(load_module(path), "BAD", {}).items():
                if eid in usable:
                    for bad in bads or []:
                        if isinstance(bad, str):
                            add(eid, bad)
        grade_fn = python_grader()
        os.chdir(tempfile.mkdtemp())
        for eid in sorted(usable):
            tried, last_pattern = 0, None
            for pattern, _, cand in mutations(sols[eid]):
                if len(out.get(eid, [])) >= WANT or tried > 45:
                    break
                if pattern == last_pattern:
                    continue  # spread the versions over different kinds of bug
                tried += 1
                if caught(grade_fn(cand, {"main": False, "cases": grade[eid]["cases"]}), partial_only=True):
                    add(eid, cand)
                    last_pattern = pattern
    else:
        for e in rust_exercises():
            g = grade.get(e["eid"])
            if g and e["eid"] in sols and not g.get("mutation") and not is_refactor(g):
                for bad in e.get("bad") or []:
                    if isinstance(bad, str):
                        add(e["eid"], bad)
    for g in grade.values():
        g.pop("mutants", None)
    for eid, lst in out.items():
        if lst:
            grade[eid]["mutants"] = lst
    counts = [len(v) for v in out.values() if v]
    print(f"buggy versions for {len(counts)} exercises ({sum(counts)} in all)")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("command", choices=["add", "bugs", "mutants"])
    args = parser.parse_args()
    content, track1 = coursepage.load_data("content"), coursepage.load_data("track1")
    if args.command == "add":
        cmd_add(content, track1)
        coursepage.save_data("track1", track1)
    elif args.command == "bugs":
        cmd_bugs(content)
    else:
        cmd_mutants(content)
    coursepage.save_data("content", content)


if __name__ == "__main__":
    main()
