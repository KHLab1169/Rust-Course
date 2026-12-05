"""Add Write the tests, Step through (Python), Listen and Interview mode to a course page (idempotent).
usage: python3 more_add.py py|rs page.html"""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
B, E = "/* MORE-JS:BEGIN */", "/* MORE-JS:END */"
ANCHOR = "\nrender();\ninitCloud();\n})();"


def find_audit(lang):
    for p in (os.path.join(HERE, "..", "dep_audit.py"),
              f"/home/claude/{'python' if lang == 'py' else 'rust'}-course/source/dep_audit.py"):
        if os.path.exists(p):
            return p


def main(lang, page):
    s = open(page, encoding="utf-8").read()
    if B in s:
        s = s[:s.index(B)] + s[s.index(E) + len(E):]
    intro = json.loads(subprocess.run([sys.executable, find_audit(lang), page, lang], env=dict(os.environ, DUMP_INTRO="1"),
                                      capture_output=True, text=True, check=True).stdout)
    after = intro.get("def" if lang == "py" else "tests #[test]") or ("6.1" if lang == "py" else "11.1")
    if lang == "py":  # tests are plain asserts on a function: both must have been taught
        after = max([after, intro.get("assert", after)], key=lambda x: [int(p) if p.isdigit() else 0 for p in x.replace("A", "").split(".")])
    pre = "var MORE_LANG = " + json.dumps(lang) + ";\nvar MORE_TESTS_AFTER = " + json.dumps(after) + ";\n"
    if lang == "py":
        pre += "var MORE_TRACER = " + json.dumps(open(os.path.join(HERE, "tracer.py"), encoding="utf-8").read()) + ";\n"
    block = B + "\n" + pre + open(os.path.join(HERE, "more.js"), encoding="utf-8").read() + "\n" + E
    s = s.replace(ANCHOR, "\n" + block + ANCHOR, 1)
    open(page, "w", encoding="utf-8").write(s)
    print(f"{lang}: write-the-tests after {after}, listen, interview" + (", step through" if lang == "py" else ""))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
