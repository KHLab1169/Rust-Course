"""Scan Rust Track 1 model answers for features the course has not taught yet.

A feature counts as taught in the first lesson whose example, deep idea, how-to
list or deep examples use it. A model answer that uses a feature taught in a
later lesson is reported.   usage: python3 gap_audit_rs.py page.html [--all]   (--all: every track, in course order)
"""
import json, re, sys
s = open(sys.argv[1]).read()
t = '<script type="application/json" id="pycc-content">'
a = s.index(t) + len(t); c = json.loads(s[a:s.index('</script>', a)])
ALL = "--all" in sys.argv
order = []
for name in (("M", "MA", "MPF") if ALL else ("M",)):
    a = s.index("\nvar " + name + "=") + len(name) + 6
    b = s.index(";\n", a)
    order += [i["id"] for m in json.loads(s[a:b]) for i in m["items"]]
pos = {k: n for n, k in enumerate(order)}
FEAT = {
    "closure": r"\|[&\w\s,():]*\|\s*[\w{(*!&]|\bmove\s*\|",
    "iterator adapter": r"\.(map|filter|fold|filter_map|flat_map|zip|enumerate|rev|take|skip|any|all|position|max_by_key|min_by_key|sum::|product)\(",
    ".iter()": r"\.(iter|into_iter|iter_mut)\(\)",
    ".collect()": r"\.collect",
    "match": r"\bmatch\b",
    "if let": r"\bif let\b",
    "while let": r"\bwhile let\b",
    "let else": r"\blet\b[^;\n]*\belse\s*\{",
    "Option": r"\b(Option<|Some\(|None\b)",
    "Result": r"\b(Result<|Ok\(|Err\()",
    "? operator": r"\)\?[;.)]",
    "struct": r"\bstruct\b",
    "enum": r"\benum\b",
    "impl": r"\bimpl\b",
    "trait": r"\btrait\b",
    "generic <T>": r"<T[:,>]",
    "lifetime": r"<'a|&'a",
    "Vec": r"\bVec<|vec!\[",
    "HashMap": r"\bHashMap\b",
    "String::from/format!": r"String::from|format!",
    "&str": r"&str\b",
    "slice &[": r"&\[|&mut \[",
    "for loop": r"\bfor \w+ in\b|\bfor \(",
    "while": r"\bwhile\b",
    "loop": r"\bloop\s*\{",
    "tuple": r"\(\w+,\s*\w+\)",
    "array [": r"\[\d+(, ?\d+)+\]|; \d+\]",
    "Box": r"\bBox<",
    "Rc": r"\bRc<",
    "RefCell": r"\bRefCell\b",
    "thread": r"\bthread::",
    "async": r"\basync\b",
    "#[test]": r"#\[test\]",
    "mod": r"\bmod \w+\s*[{;]",
    "derive": r"#\[derive",
    "dyn": r"\bdyn\b",
    "as cast": r"\bas (u|i|f)\d+",
    "Arc": r"\bArc<|Arc::new", "Mutex": r"\bMutex\b", "RwLock": r"\bRwLock\b", "channel": r"mpsc::|channel\(",
    "await": r"\.await\b", "impl Trait": r"impl\s+(Fn|Iterator|Display|Future)\b", "where clause": r"\bwhere\b\s*\n|\bwhere\s+\w+:",
    "macro_rules!": r"macro_rules!", "unsafe": r"\bunsafe\b", "Weak": r"\bWeak<", "Cow": r"\bCow<",
    "lifetime 'static": r"'static", "PhantomData": r"PhantomData", "Pin": r"\bPin<", "serde": r"\bserde\b",
    "Iterator impl": r"impl\s+Iterator\s+for", "From impl": r"impl\s+From<", "Error trait": r"impl\s+(std::)?error::Error|impl Error for",
    "OnceLock/LazyLock": r"OnceLock|LazyLock", "BTreeMap/HashSet": r"\b(BTreeMap|HashSet|BTreeSet|VecDeque)\b",
    "From/try_from": r"::(from|try_from)\(",
}
def strip(code):
    code = re.sub(r"//[^\n]*", "", code)
    return re.sub(r'"(\\.|[^"\\])*"', '""', code)
def teach(lid):
    L = c["lessons"].get(lid, {}); d = c["deep"].get(lid, {}) or {}
    parts = [((L.get("example") or {}).get("code") or "")]
    parts += [x.get("code", "") for x in d.get("examples", [])]
    txt = " ".join(d.get("idea", []) + d.get("how", []))
    parts += re.findall(r"`([^`]+)`", txt)
    return strip("\n".join(parts))
first = {}
for lid in order:
    tx = teach(lid)
    for f, rx in FEAT.items():
        if f not in first and re.search(rx, tx):
            first[f] = lid
for lid in order:
    for eid, e in (c["lessons"].get(lid, {}).get("exercises") or {}).items():
        sol = strip(e.get("solution") or "")
        if (e.get("lang") or "rust") != "rust": continue
        late = [(f, first.get(f, "never")) for f, rx in FEAT.items()
                if re.search(rx, sol) and (first.get(f) is None or pos[first[f]] > pos[lid])]
        if late:
            print(eid, "->", ", ".join(f"{f} (taught {w})" for f, w in late))
print("\nfirst taught:", json.dumps(first))
