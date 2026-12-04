"""Compile and run the Rust page items the dependency fixes touched; compare stored outputs.
usage: verify_page.py page.html"""
import json, os, re, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from page_lib import Page
P = Page(sys.argv[1])
W = tempfile.mkdtemp(prefix="rsv_")
EX = [("1.2", "Asking the compiler about itself"), ("1.3", "Your Cargo.toml, read at compile time"), ("2.3", "The finished game, with scripted guesses"),
      ("3.1", "mut, const and shadowing side by side"), ("3.3", "Tuples and arrays together"), ("3.4", "Expressions everywhere"),
      ("3.5", "loop with a value, labels, ranges"), ("4.1", "Moves, clones, copies and scopes"), ("4.3", "Shared and mutable borrows in practice"),
      ("4.4", "first_word and friends with slices"), ("4.4", "A slice keeps its source borrowed"), ("6.2", "Binding data, guards and catch-alls"),
      ("6.3", "if let, let-else and while let"), ("7.1", "A library function and a thin main in one file"), ("7.3", "use, as, super and pub use"),
      ("8.1", "Building, reading and changing a Vec"), ("8.2", "Building strings and counting the right units"), ("8.3", "Word counts with entry, sorted for stable output"),
      ("9.1", "A panic stops the program with a message"), ("9.1", "expect puts your explanation into the panic"), ("9.3", "A type that can only hold valid values"),
      ("10.4", "All three in one signature"), ("11.1", "A tested module with every kind of check"), ("11.2", "Ignored tests and captured output"),
      ("12.2", "Config, run and a thin main"), ("12.2", "The same pieces with match and process::exit"),
      ("12.3", "Without the lifetime the compiler cannot tell what the result borrows"), ("12.4", "Both searches, tested, and a config that reads the environment")]
EG = ["3.3", "8.3", "9.3"]
SOL = "2.3b 3.2b 3.3a 3.4a 3.5b 4.1b 4.3a 4.4a 4.4b 5.2a 5.3a 6.1a 6.2b 6.3b 7.2b 7.3a 8.1a 8.1b 8.2a 8.2b 8.3a 8.3b 9.1b 9.2a 9.3a 10.1a 10.1b 10.2a 10.2b 10.3b 10.4a 10.4b 12.2b 12.3a 12.3b 12.4a 12.4b".split()
STDIN = {"The finished game, with scripted guesses": "50\ntwenty\n25\n40\n42\n99\n"}
bad = 0


def rustc(code, name, test=False, run=True, stdin=""):
    d = os.path.join(W, name); os.makedirs(d, exist_ok=True)
    src = os.path.join(d, "main.rs"); open(src, "w").write(code)
    args = ["rustc", "--edition", "2021", "-A", "dead_code", "-A", "unused", "-o", os.path.join(d, "prog"), src]
    if test:
        args.insert(1, "--test")
    elif "fn main" not in code:
        args[1:1] = ["--crate-type", "lib"]
    r = subprocess.run(args, capture_output=True, text=True, cwd=d)
    if r.returncode or not run or ("fn main" not in code and not test):
        return r.returncode, r.stderr, ""
    p = subprocess.run([os.path.join(d, "prog")] + (["--test-threads=1"] if test else []), input=stdin, capture_output=True, text=True, cwd=d, timeout=20)
    return 0 if not test else p.returncode, r.stderr, p.stdout + p.stderr


def norm(s):
    s = re.sub(r"\n+", "\n", s.strip())
    return re.sub(r"panicked at [^:]+:", "panicked at X:", s)


for lid, title in EX:
    x = P.ex_by_title(lid, title)
    if x is None:
        print("MISSING", lid, title); bad += 1; continue
    code, want = x["code"], x.get("output", "")
    if "rand::" in code or "env!(\"CARGO" in code:
        print(f"skip (needs cargo) {lid} {title}"); continue
    if want.startswith("error"):
        rc, err, _ = rustc(code, f"e{lid}", run=False)
        ok = rc != 0 and want.split("\n")[0] in err
        if not ok or True:
            first = [l for l in err.split("\n") if l.startswith("error")][:1]
        print(("ok  " if ok else "BAD ") + f"{lid} {title}: compile error {first}"); bad += not ok
        if ok and want.strip() != "\n".join(err.strip().split("\n")[:len(want.strip().split(chr(10)))]).strip():
            print("     (error text differs in detail)")
        continue
    test = "running " in want
    rc, err, out = rustc(code, f"x{lid}{len(title)}", test=test, stdin=STDIN.get(title, ""))
    ok = norm(out) == norm(want) if not test else all(l.split(" ... ")[0] in out for l in want.split("\n") if l.startswith("test tests::"))
    print(("ok  " if ok else "BAD ") + f"{lid} {title}")
    if not ok:
        bad += 1; print("   compile:", err[:600]); print("   got:\n" + out[:800]); print("   want:\n" + want[:800])
for lid in EG:
    x = P.eg(lid)
    rc, err, out = rustc(x["code"], f"g{lid}")
    ok = norm(out) == norm(x["output"])
    print(("ok  " if ok else "BAD ") + f"{lid} first example"); bad += not ok
    if not ok: print(err[:500], out, "\nwant\n", x["output"])
for eid in SOL:
    code = P.exercise(eid)["solution"]
    if "rand::" in code:
        print(f"skip (needs cargo) {eid}"); continue
    test = "#[test]" in code
    rc, err, out = rustc(code, f"s{eid}", test=test, run=True, stdin="")
    ok = rc == 0 and "error" not in err.split("warning")[0][:5]
    print(("ok  " if ok else "BAD ") + f"{eid}" + ("" if ok else "\n" + err[:800] + out[:400])); bad += not ok
print("PROBLEMS" if bad else "ALL GOOD", bad)
