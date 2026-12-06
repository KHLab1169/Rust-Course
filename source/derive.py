"""Recompute page/data/derived.json: facts the page needs that are worked out from the course itself.

    uv run source/derive.py      (then uv run source/build.py)

- pro_after: for each "How a pro would write it" rule, the lesson that teaches what it suggests
  (from dep_audit.py's table of where each concept is introduced).
- pro_skip: the rules each exercise's own model answer uses, so a note never contradicts it.
- tests_after: the first lesson where "Write the tests" makes sense.
"""

import importlib.util
import json
import os
import subprocess
import sys

import coursepage

ROOT = coursepage.ROOT
PAGE = ROOT / "page"
# Rust rules built on iterator adaptors wait for the iterator chapter, whatever the prose table says.
RS_AFTER = {
    "pushloop": "13.2",
    "strloop": "13.2",
    "sumloop": "13.2",
    "countloop": "13.2",
    "anyloop": "13.2",
    "maxloop": "13.2",
    "enumcount": "13.2",
    "countany": "13.2",
    "foriter": "8.1",
    "unwrapq": "9.2",
    "matchq": "9.2",
    "stringnew": "4.1",
}


def lesson_key(lesson_id: str):
    return [int(p) if p.isdigit() else 0 for p in lesson_id.replace("A", "").split(".")]


def main() -> None:
    lang = json.loads((PAGE / "course.json").read_text(encoding="utf-8"))["language"]
    page = ROOT / "build" / "page.html"
    audit = subprocess.run(
        [sys.executable, str(ROOT / "source" / "dep_audit.py"), str(page), lang],
        env=dict(os.environ, DUMP_INTRO="1"),
        capture_output=True,
        text=True,
        check=True,
    )
    intro = json.loads(audit.stdout)
    _, content, _ = coursepage.read(page)
    want = "python" if lang == "py" else "rust"
    sols = {
        eid: e["solution"]
        for lesson in content["lessons"].values()
        for eid, e in lesson.get("exercises", {}).items()
        if e.get("lang") == want and e.get("solution")
    }
    if lang == "py":
        spec = importlib.util.spec_from_file_location("pro_notes", PAGE / "py" / "pro_notes.py")
        pro = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(pro)
        after = {rid: intro.get(concept) for rid, concept, *_ in pro.R}
        skip = {eid: sorted({n["rule"] for n in pro.pro_notes(sol)}) for eid, sol in sols.items()}
        tests_after = max(intro.get("def", "6.1"), intro.get("assert", "6.1"), key=lesson_key)
    else:
        engine = (PAGE / "js" / "app" / "pro-rules.js").read_text(encoding="utf-8")
        script = (
            engine + "\nvar S = JSON.parse(require('fs').readFileSync(0, 'utf8')), o = {};"
            "for (var k in S) o[k] = PRO_RS.notes(S[k]).map(function (n) { return n.rule; });"
            "process.stdout.write(JSON.stringify({skip: o, rules: PRO_RS.rules.map(function (r) { return [r.id, r.concept]; })}));"
        )
        got = json.loads(
            subprocess.run(
                ["node", "-e", script], input=json.dumps(sols), capture_output=True, text=True, check=True
            ).stdout
        )
        skip = got["skip"]
        after = {rid: RS_AFTER.get(rid) or intro.get(concept) for rid, concept in got["rules"]}
        tests_after = intro.get("tests #[test]", "11.1")
    derived = {
        "lang": lang,
        "pro_after": {k: v for k, v in after.items() if v},
        "pro_skip": {k: v for k, v in sorted(skip.items()) if v},
        "tests_after": tests_after,
    }
    (PAGE / "data" / "derived.json").write_text(
        json.dumps(derived, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
    )
    print(
        f"derived.json: {len(derived['pro_after'])} rules, {len(derived['pro_skip'])} exercises with skips, tests after {tests_after}"
    )


if __name__ == "__main__":
    main()
