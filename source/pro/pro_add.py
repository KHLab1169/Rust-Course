"""Add 'How a pro would write it' notes to a course page (idempotent).
usage: python3 pro_add.py py|rs page.html
After a fully passing submission, the learner's code is checked for idioms an experienced developer
would use. A note shows only if the exercise's lesson comes after the lesson that teaches what it
suggests, and never for a rule the exercise's own model answer uses (so it can't contradict it)."""
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
B, E = "/* PRO-JS:BEGIN */", "/* PRO-JS:END */"
ANCHOR = "\nrender();\ninitCloud();\n})();"
T = '<script type="application/json" id="pycc-content">'
# Rust rules that rely on iterator adaptors wait for the iterator chapter, whatever the prose table says.
RS_AFTER = {"pushloop": "13.2", "strloop": "13.2", "sumloop": "13.2", "countloop": "13.2", "anyloop": "13.2",
            "maxloop": "13.2", "enumcount": "13.2", "countany": "13.2", "foriter": "8.1",
            "unwrapq": "9.2", "matchq": "9.2", "stringnew": "4.1"}


def find_audit(lang):
    for p in (os.path.join(HERE, "..", "dep_audit.py"),
              f"/home/claude/{'python' if lang == 'py' else 'rust'}-course/source/dep_audit.py"):
        if os.path.exists(p):
            return p
    raise SystemExit("dep_audit.py not found")


def main(lang, page):
    s = open(page, encoding="utf-8").read()
    if B in s:
        s = s[:s.index(B)] + s[s.index(E) + len(E):]
    intro = json.loads(subprocess.run([sys.executable, find_audit(lang), page, lang], env=dict(os.environ, DUMP_INTRO="1"),
                                      capture_output=True, text=True, check=True).stdout)
    a = s.index(T) + len(T)
    c = json.loads(s[a:s.index("</script>", a)])
    want = "python" if lang == "py" else "rust"
    sols = {eid: e["solution"] for L in c["lessons"].values() for eid, e in L.get("exercises", {}).items()
            if e.get("lang") == want and e.get("solution")}
    if lang == "py":
        sys.path.insert(0, HERE)
        import pro_py
        rules = {rid: concept for rid, concept, *_ in pro_py.R}
        after = {rid: intro.get(concept) for rid, concept in rules.items()}
        skip = {eid: sorted({n["rule"] for n in pro_py.pro_notes(sol)}) for eid, sol in sols.items()}
        engine = "var PRO_PY = " + json.dumps(open(os.path.join(HERE, "pro_py.py"), encoding="utf-8").read()) + ";\n"
    else:
        js = open(os.path.join(HERE, "pro_rs.js"), encoding="utf-8").read()
        out = subprocess.run(["node", "-e", js + "\nvar S=JSON.parse(require('fs').readFileSync(0,'utf8'));var o={};"
                              "for(var k in S){o[k]=PRO_RS.notes(S[k]).map(function(n){return n.rule;});}"
                              "process.stdout.write(JSON.stringify({skip:o,rules:PRO_RS.rules.map(function(r){return [r.id,r.concept];})}));"],
                             input=json.dumps(sols), capture_output=True, text=True, check=True).stdout
        got = json.loads(out)
        skip = got["skip"]
        after = {rid: RS_AFTER.get(rid) or intro.get(concept) for rid, concept in got["rules"]}
        engine = js.replace("if (typeof module !== \"undefined\") module.exports = PRO_RS;", "") + "\n"
    skip = {k: v for k, v in skip.items() if v}
    after = {k: v for k, v in after.items() if v}
    hook = open(os.path.join(HERE, "pro_hook.js"), encoding="utf-8").read()
    block = (B + "\n(function(){\n" + engine + "var PRO_AFTER = " + json.dumps(after) + ";\nvar PRO_SKIP = " + json.dumps(skip)
             + ";\nvar PRO_LANG = " + json.dumps(lang) + ";\n" + hook + "\n})();\n" + E)
    s = s.replace(ANCHOR, "\n" + block + ANCHOR, 1)
    open(page, "w", encoding="utf-8").write(s)
    print(f"{lang}: pro notes, {len(after)} rules, model answers use {sum(len(v) for v in skip.values())} rule(s) in {len(skip)} exercises")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
