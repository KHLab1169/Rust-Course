"""Practice data worked out from each exercise's model answer, wrong answers and tests, written into
each exercise's generated.json under lessons/ (then run tools.derive and tools.build).

    uv run python -m tools.content.practice bugs      # "Find the bug": one planted bug per graded exercise
    uv run python -m tools.content.practice mutants   # "Write the tests": up to 3 buggy versions per exercise

Run bugs, then mutants: the key order in the data depends on it. Every bug comes from a hand-written
wrong answer that tools.check_all proves fails, or (Python) from a small change to the model answer
that the exercise's own tests catch.
"""

import argparse
import difflib
import json
import os
import re
import signal
import subprocess
import sys
import tempfile

from .. import coursepage, lessons

ROOT = coursepage.ROOT
MUTANTS_PER_EXERCISE = 3  # buggy versions per exercise for "Write the tests"
MOST_CHANGED_LINES = (
    3  # a wrong answer is a usable "Find the bug" only if it changes this many lines or fewer
)
MOST_MUTATIONS_TRIED = 45  # per exercise, so one exercise can't take minutes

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


def course_language():
    """ "py" or "rs", from page/course.json."""
    return json.loads((ROOT / "page" / "course.json").read_text(encoding="utf-8"))["language"]


def model_answers(content):
    """{exercise id: model answer} for every exercise on the page."""
    return {
        eid: exercise.get("solution") or ""
        for lesson in content["lessons"].values()
        for eid, exercise in lesson.get("exercises", {}).items()
    }


def is_refactor(spec):
    """Refactoring exercises are graded on how the code is written, not what it does: no bugs for them."""
    return any(case.get("name") == "Cleaned up" or case.get("forbid") for case in spec.get("cases", []))


def is_graded(spec):
    """An exercise with tests that grade the whole answer (not a partial, self-checked one)."""
    return bool(spec and spec.get("cases") and not spec.get("partial"))


def changed_lines(before, after):
    """(how many lines differ, first changed line in after, counted from 1, or None)."""
    ops = [
        op
        for op in difflib.SequenceMatcher(
            None, before.rstrip("\n").split("\n"), after.rstrip("\n").split("\n")
        ).get_opcodes()
        if op[0] != "equal"
    ]
    return sum(max(i2 - i1, j2 - j1) for _, i1, i2, j1, j2 in ops), (ops[0][3] + 1 if ops else None)


def small_wrong_answers(model_answer, wrong_answers):
    """The wrong answers that change at most MOST_CHANGED_LINES lines, smallest change first, as
    (lines changed, first changed line, code)."""
    found = []
    for wrong in wrong_answers or []:
        if isinstance(wrong, str) and wrong.strip() != model_answer.strip():
            count, line = changed_lines(model_answer, wrong)
            if count:
                found.append((count, line, wrong.rstrip("\n") + "\n"))
    return [w for w in sorted(found, key=lambda w: w[0]) if w[0] <= MOST_CHANGED_LINES]


def python_grader():
    """A grade(code, spec) function that runs page/py/grader.py here, in CPython, with a time limit."""
    grader = coursepage.load_module(ROOT / "page" / "py" / "grader.py")

    timed_out = []

    def timeout(*_):
        timed_out.append(True)
        raise TimeoutError()

    signal.signal(signal.SIGALRM, timeout)

    def grade(code, spec):
        """Test results, or None if the code is too slow or crashes the grader.

        Code that reaches the time limit is never usable, even when the grader turns the interruption
        into an ordinary failed test: whether the result came back before the next interruption
        depended on how busy the machine was (#52), and a learner's tests would crawl on it anyway.
        """
        timed_out.clear()
        try:
            signal.setitimer(signal.ITIMER_REAL, 4, 0.3)  # keep interrupting until grading gives up
            results = json.loads(grader.grade(code, json.dumps(spec)))
        except BaseException:  # noqa: BLE001 - a hang or crash just means "not a usable bug"
            return None
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        return None if timed_out else results

    return grade


def mutations(model_answer):
    """Every one-line change of the model answer, in MUTATIONS order, as (pattern, line number, code)."""
    lines = model_answer.split("\n")
    for pattern, replacement in MUTATIONS:
        for i, line in enumerate(lines):
            code = line.split("#")[0]
            if not re.search(pattern, code) or line.strip().startswith(
                ("def ", "import", "from ", "class ", '"""', "print(f")
            ):
                continue
            changed = re.sub(pattern, replacement, code, count=1) + line[len(code) :]
            if changed != line:
                yield pattern, i + 1, "\n".join(lines[:i] + [changed] + lines[i + 1 :]).rstrip("\n") + "\n"


def caught(results, partial_only):
    """The tests catch this version (and, if partial_only, not by failing every test); a syntax error
    doesn't count."""
    if not results:
        return False
    failed = [r for r in results if not r["ok"]]
    if not failed or any(
        "SyntaxError" in r.get("msg", "") or "IndentationError" in r.get("msg", "") for r in failed
    ):
        return False
    return len(failed) < len(results) or not partial_only


def write_bugs(content, language):
    """Set each graded exercise's "bug" and "bugLine": the smallest hand-written wrong answer, or
    (Python) the first mutation of the model answer that the tests catch."""
    specs, answers, bugs = content["grade"], model_answers(content), {}
    wrong_answers = lessons.wrong_answers()
    for eid, wrong in wrong_answers.items():
        spec = specs.get(eid)
        usable = is_graded(spec) if language == "py" else bool(spec)
        if usable and not is_refactor(spec):
            small = small_wrong_answers(answers.get(eid) or "", wrong)
            if small:
                bugs[eid] = {"code": small[0][2], "line": small[0][1]}
    if language == "py":
        grade = python_grader()
        os.chdir(tempfile.mkdtemp())
        for eid, spec in specs.items():
            if eid in bugs or not is_graded(spec) or not answers.get(eid) or is_refactor(spec):
                continue
            fallback = None  # a mutation that fails every test: used only if nothing better turns up
            for _, line, candidate in mutations(answers[eid]):
                results = grade(candidate, spec)
                if caught(results, partial_only=True):
                    bugs[eid] = {"code": candidate, "line": line}
                    break
                if fallback is None and caught(results, partial_only=False):
                    fallback = {"code": candidate, "line": line}
            if eid not in bugs and fallback:
                bugs[eid] = fallback
    for spec in specs.values():
        spec.pop("bug", None)
        spec.pop("bugLine", None)
    for eid, bug in bugs.items():
        specs[eid]["bug"], specs[eid]["bugLine"] = bug["code"], bug["line"]
    graded = [spec for spec in specs.values() if is_graded(spec)]
    print(f"bug versions for {len(bugs)} of {len(graded)} graded exercises")


def write_mutants(content, language):
    """Set each exercise's "mutants": up to MUTANTS_PER_EXERCISE buggy versions, hand-written wrong
    answers first, then (Python) mutations of the model answer that some tests catch."""
    specs, answers = content["grade"], model_answers(content)
    mutants: dict[str, list[str]] = {}

    def normalised(code):
        return "\n".join(line.rstrip() for line in code.strip().split("\n"))

    def add(eid, code):
        versions = mutants.setdefault(eid, [])
        if (
            len(versions) < MUTANTS_PER_EXERCISE
            and normalised(code) != normalised(answers[eid])
            and all(normalised(code) != normalised(v) for v in versions)
        ):
            versions.append(code)

    wrong_answers = lessons.wrong_answers()
    if language == "py":
        usable = {
            eid
            for eid, spec in specs.items()
            if is_graded(spec) and not spec.get("main") and answers.get(eid) and not is_refactor(spec)
        }
        for eid, wrong in wrong_answers.items():
            if eid in usable:
                for code in wrong or []:
                    if isinstance(code, str):
                        add(eid, code)
        grade = python_grader()
        os.chdir(tempfile.mkdtemp())
        for eid in sorted(usable):
            tried, last_pattern = 0, None
            for pattern, _, candidate in mutations(answers[eid]):
                if len(mutants.get(eid, [])) >= MUTANTS_PER_EXERCISE or tried > MOST_MUTATIONS_TRIED:
                    break
                if pattern == last_pattern:
                    continue  # spread the versions over different kinds of bug
                tried += 1
                if caught(grade(candidate, {"main": False, "cases": specs[eid]["cases"]}), partial_only=True):
                    add(eid, candidate)
                    last_pattern = pattern
    else:
        for eid, wrong in wrong_answers.items():
            spec = specs.get(eid)
            if spec and eid in answers and not spec.get("mutation") and not is_refactor(spec):
                for code in wrong or []:
                    if isinstance(code, str):
                        add(eid, code)
    for spec in specs.values():
        spec.pop("mutants", None)
    for eid, versions in mutants.items():
        if versions:
            specs[eid]["mutants"] = versions
    counts = [len(v) for v in mutants.values() if v]
    print(f"buggy versions for {len(counts)} exercises ({sum(counts)} in all)")


def main():
    parser = argparse.ArgumentParser(description="Write the Find the bug and Write the tests data.")
    parser.add_argument("command", choices=["bugs", "mutants"])
    args = parser.parse_args()
    if os.environ.get("PYTHONHASHSEED") != "0":
        # The order of a set of strings changes from run to run unless the hash seed is fixed, and with it
        # whether some versions pass a test (list(set(...)) can come out sorted by chance). Run again with
        # a fixed seed, so the same code always gives the same data (#52).
        again = [sys.executable, "-m", "tools.content.practice", args.command]
        sys.exit(subprocess.run(again, env={**os.environ, "PYTHONHASHSEED": "0"}, cwd=ROOT).returncode)
    content = coursepage.load_data("content")
    if args.command == "bugs":
        write_bugs(content, course_language())
    else:
        write_mutants(content, course_language())
    coursepage.save_data("content", content)


if __name__ == "__main__":
    main()
