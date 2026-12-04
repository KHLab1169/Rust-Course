"""Rust course: warm-ups (every exercise id ending in w), level-by-level hints and prerequisite fixes, applied to the page.

Reads the practice specs (the source of truth) and copies the changed exercises into the page:
the lesson list, the lesson content and the grader spec. Also adds a lesson 3.2 deep example that
splits an amount down a ladder of units.   usage: python3 rs_apply.py page.html   (idempotent)
"""
import importlib.util, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rspec, rsgrade  # noqa: E402
for f in ("rs_practice1.py", "rs_practice2.py", "rs_practice3.py", "rs_practice4.py"):
    p = os.path.join(HERE, "specs", f)
    sp = importlib.util.spec_from_file_location(f[:-3], p)
    sp.loader.exec_module(importlib.util.module_from_spec(sp))
CHANGED = ["3.1c", "3.2c", "4.3c", "6.3c", "7.1c", "15.2c"]
CHANGED += [e["eid"] for e in rspec.EXERCISES if e["eid"].endswith("w")]  # every warm-up
# dependency order: practice uses only what its lesson or an earlier one taught (depfix/)
CHANGED += ["1.1c", "1.2c", "1.3c", "2.1c", "2.2c", "2.3c", "3.3c", "3.4c", "3.5c", "4.1c", "4.2c", "4.4c", "5.1c", "5.2c",
            "5.3c", "6.1c", "6.2c", "7.4c", "8.2c", "8.3c", "9.1c", "9.2c", "10.2c", "10.4c", "11.2c", "12.1c",
            "12.2c", "12.3c", "12.4c", "13.1c"]
CHANGED = list(dict.fromkeys(CHANGED))
EX = {e["eid"]: e for e in rspec.EXERCISES if e["eid"] in CHANGED}
assert set(EX) == set(CHANGED), set(CHANGED) - set(EX)

LADDER = {
    "lang": "rust",
    "title": "The same two questions, down a ladder: making change",
    "code": """fn main() {
    let cents: u32 = 297;

    let dollars = cents / 100; // full dollars
    let left = cents % 100; // what is left: 97

    let quarters = left / 25; // full quarters in 97
    let left = left % 25; // shadowing: the new leftover, 22

    let dimes = left / 10;
    let pennies = left % 10;

    println!("{dollars} dollars, {quarters} quarters, {dimes} dimes, {pennies} cents");

    let total: u32 = 3661;
    println!("{} h {} min {} s", total / 3600, total % 3600 / 60, total % 60);
}""",
    "output": "2 dollars, 3 quarters, 2 dimes, 2 cents\n1 h 1 min 1 s",
    "note": "Each step asks \"how many full ones?\" with `/` and \"what is left?\" with `%`, and only the leftover goes down to the next step. Shadowing `left` (lesson 3.1) keeps one name for \"what is still to split\". The last line does the same for seconds in one go: `total % 3600 / 60` takes what is left after the hours, then counts its full minutes.",
}


def main(path):
    s = open(path, encoding="utf-8").read()
    t = '<script type="application/json" id="pycc-content">'
    a = s.index(t) + len(t); b = s.index("</script>", a)
    c = json.loads(s[a:b])
    for eid, e in EX.items():
        lid = e["lesson"]
        c["lessons"][lid]["exercises"][eid] = {"lang": "rust", "hints": e["hints"],
                                               "solution": e["solution"].rstrip("\n"), "explain": e["explain"]}
        gs = dict(e["spec"]); gs["tests"] = rsgrade.test_module(gs)
        c["grade"][eid] = gs
    exs = c["deep"]["3.2"].setdefault("examples", [])
    exs[:] = [x for x in exs if x.get("title") != LADDER["title"]] + [LADDER]
    s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
    # lesson list: titles and prompts, warm-up just before the practice problem
    a = s.index("\nvar M=") + 7; b = s.index(';\nM.forEach(function(m){m.track="F"')
    M = json.loads(s[a:b])
    for m in M:
        for it in m["items"]:
            for eid, e in EX.items():
                if e["lesson"] != it["id"]:
                    continue
                row = {"id": eid, "t": e["title"], "p": e["prompt"]}
                ids = [x["id"] for x in it["ex"]]
                if eid in ids:
                    it["ex"][ids.index(eid)] = row
                else:
                    it["ex"].insert(ids.index(eid[:-1] + "c"), row)
                    it["min"] += 10
    s = s[:a] + json.dumps(M, ensure_ascii=False, separators=(",", ":")) + s[b:]
    open(path, "w", encoding="utf-8").write(s)
    print("applied:", ", ".join(CHANGED))


if __name__ == "__main__":
    main(sys.argv[1])
