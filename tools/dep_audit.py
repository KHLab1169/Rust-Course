"""Dependency audit: is anything used before the course has introduced it?

For each concept the table gives a pattern for using it in code, and a pattern for explaining it in a
lesson's prose (idea and how-to text). A concept counts as introduced in the first lesson whose prose
explains it (sentences that only point ahead, like "chapter 8 covers this", don't count), or at the
lesson the table pins it to. Every piece of content is then checked in course order: first example,
worked examples and their quick checks, transfer checks, practice prompts, starter code, hints,
model answers, chapter quizzes and recaps.

usage: uv run python -m tools.dep_audit page.html py|rs [--map] [--show] [--json out.json]

  --map   print where each concept is introduced
  --show  under each finding, print the code lines that use the concept
"""

import json
import os
import re
import sys

from . import coursepage

PATH, COURSE = sys.argv[1], sys.argv[2]
SHOW_MAP = "--map" in sys.argv
SHOW_LINES = "--show" in sys.argv

# name: (code pattern, prose pattern, pinned intro lesson or None)
PY = {
    "print()": (r"\bprint\(", r"print\(", None),
    "input()": (r"\binput\(", r"input\(", None),
    "int()/float()": (r"\b(int|float)\(", r"`(int|float)\(|\b(int|float)\(\)", None),
    "str()": (r"\bstr\(", r"`str\(|\bstr\(\)", None),
    "len()": (r"\blen\(", r"`len\b", None),
    "round()": (r"\bround\(", r"`round\b", None),
    "abs()": (r"\babs\(", r"abs\(", None),
    "type()": (r"\btype\(", r"`type\(|`type`", None),
    "import": (r"^\s*import \w", r"`import |\bimport\b", None),
    "from ... import": (r"^\s*from [\w.]+ import", r"from \w+ import", None),
    "import ... as": (r"^\s*import \w+ as \w+", r"import \w+ as\b|`as`", None),
    "list literal": (r"=\s*\[[^\]\n]*,[^\]\n]*\]|\(\s*\[[^\]\n]*,[^\]\n]*\]", r"\blists?\b", None),
    "slicing": (r"\w\[\s*-?\w*\s*:\s*-?\w*\s*(:\s*-?\w*\s*)?\]", r"slic", None),
    "in (membership)": (
        r"^(?!\s*for\b)(?!.*\bfor\b.*\bin\b).*\S\s+(not\s+)?in\s+[\w\[\"'(]",
        r"`in`|\bmembership\b|`not in`",
        None,
    ),
    "min()/max()": (r"\b(min|max)\(", r"`(min|max)\(", None),
    "sum()": (r"\bsum\(", r"`sum\(", None),
    "list methods": (
        r"\.(append|extend|insert|pop|remove|reverse)\(",
        r"\.(append|extend|insert|pop|remove)\(",
        None,
    ),
    ".sort()": (r"\.sort\(", r"\.sort\(", None),
    "del": (r"^\s*del\s", r"`del\b|\bdel\b", None),
    "tuple unpacking": (r"^\s*\w+\s*,\s*[\w*]+\s*(,\s*\w+\s*)*=(?!=)", r"unpack", None),
    "f-strings": (r"(?<![\w])f\"|(?<![\w])f'", r"f-string|\bf\"|`f'", None),
    ".format()": (r"\.format\(", r"\.format\(", None),
    "format specs": (r"\{[^{}\n]*:[<>^]?[0-9,]*\.?[0-9]*[dfse%xob]\}", r"format spec|`:\.\d?f|\.2f", None),
    "split/join": (r"\.(split|join)\(", r"\.(split|join)\(", None),
    "upper/lower/title": (r"\.(upper|lower|title|capitalize)\(", r"\.(upper|lower|title)\(", None),
    "strip": (r"\.(strip|lstrip|rstrip)\(", r"\.strip\(", None),
    "replace": (r"\.replace\(", r"\.replace\(", None),
    "find/count/index": (r"\.(find|count|index)\(", r"`(find|count|index)\(", None),
    "startswith/endswith": (r"\.(startswith|endswith)\(", r"\.(startswith|endswith)\(", None),
    "isdigit/isalpha": (r"\.(isdigit|isalpha|isalnum|isspace|isupper|islower)\(", r"isdigit|isalpha", None),
    "dict literal": (r"\{\s*[\"'][^\"'\n]+[\"']\s*:|\bdict\(", r"dictionar", "4.1"),
    "dict methods": (
        r"\.(get|items|keys|values|setdefault|update|popitem)\(",
        r"\.(get|items|keys|values)\(",
        None,
    ),
    "print sep/end": (r"print\([^\n]*\b(sep|end)=", r"\b(sep|end)=", None),
    "augmented assignment": (r"\w\]?\s*(\+|-|\*|/|//|%|\*\*)=(?!=)", r"\+=|augmented", "5.2"),
    "if": (r"^\s*if\b|\bif\b[^\n]*\belse\b", r"`if\b|\bif statement|\bif\b", "5.3"),
    "comparisons": (r"==|!=|<=|>=", r"==|comparison", "1.2"),
    "and/or/not": (r"\b(and|or)\b|\bnot\b(?! in)", r"`(and|or|not)`|\bboolean operator", "1.2"),
    "True/False": (r"\b(True|False)\b", r"\b(True|False)\b", None),
    "assert": (r"^\s*assert\b", r"assert", None),
    "while": (r"^\s*while\b", r"while", "5.5"),
    "for": (r"^\s*for\b", r"`for\b|\bfor loop", "5.5"),
    "range()": (r"\brange\(", r"range\(", None),
    "break/continue": (r"^\s*(break|continue)\b", r"`(break|continue)`|\bbreak\b", None),
    "enumerate/zip": (r"\b(enumerate|zip)\(", r"(enumerate|zip)\(", None),
    "sorted()/reversed()": (r"\b(sorted|reversed)\(", r"(sorted|reversed)\(", None),
    "comprehensions": (
        r"\[[^\]\n]*\bfor\b[^\]\n]*\bin\b|\{[^}\n]*\bfor\b[^}\n]*\bin\b",
        r"comprehension",
        None,
    ),
    "pass": (r"^\s*pass\b", r"`pass`", None),
    "def": (r"^\s*def\b", r"`def\b|\bdef\b", "6.1"),
    "return": (r"^\s*return\b", r"`return`|\breturn\b", "6.1"),
    "None": (r"\bNone\b", r"\bNone\b", None),
    "default parameters": (r"^\s*def \w+\([^)]*\w\s*=", r"default", "6.3"),
    "keyword arguments": (r"\w\([^)\n]*\b(?!sep|end)\w+=(?!=)", r"keyword argument", None),
    "*args/**kwargs": (r"^\s*def \w+\([^)]*\*", r"\*args|\*\*kwargs|collecting", None),
    "global/nonlocal": (r"^\s*(global|nonlocal)\b", r"`global`|\bglobal\b", None),
    "lambda": (r"\blambda\b", r"lambda", None),
    "map()/filter()": (r"\b(map|filter)\(", r"`(map|filter)\(", None),
    "class": (r"^\s*class\b", r"`class\b|\bclass\b", None),
    "__init__": (r"__init__", r"__init__", None),
    "inheritance": (r"^\s*class \w+\(\w", r"inherit|superclass|subclass", "7.4"),
    "isinstance()": (r"\b(isinstance|issubclass|hasattr|getattr)\(", r"(isinstance|hasattr)\(", None),
    "super()": (r"\bsuper\(", r"super\(", None),
    "raise": (r"^\s*raise\b", r"`raise\b|\braise\b", "8.1"),
    "try/except": (r"^\s*(try|except)\b", r"`try`|`except|\btry\b", "8.2"),
    "finally": (r"^\s*finally\b", r"finally", "8.3"),
    "dunder methods": (r"def __(?!init__)\w+__\(", r"__(len|getitem|str|repr|eq|iter|next)__", None),
    "@property etc.": (
        r"@(property|staticmethod|classmethod)",
        r"@?(property|staticmethod|classmethod)",
        None,
    ),
    "iter()/next()": (r"\b(iter|next)\(", r"`(iter|next)\(|\biterator", "9.4"),
    "yield": (r"\byield\b", r"yield|generator", "9.5"),
    "sys": (r"\bsys\.\w", r"\bsys\b", "10.1"),
    "os": (r"\bos\.\w", r"\bos\b|os\.path", None),
    "sets": (r"\bset\(|=\s*\{[^:{}\n]+,[^:{}\n]+\}", r"\bsets?\b", "10.4"),
    "random": (r"\brandom\.\w|from random", r"\brandom\b", "10.5"),
    "json": (r"\bjson\.\w", r"\bjson\b", None),
    "re": (r"\bre\.\w+\(", r"regular expression|\bre\.", "10.6"),
    "collections": (
        r"\b(Counter|defaultdict|deque|namedtuple|OrderedDict)\(",
        r"Counter|defaultdict|deque|namedtuple",
        "10.4",
    ),
    "datetime/time": (r"\b(datetime|time)\.\w", r"datetime|\btime\b module|`time\.", None),
    "open()/files": (r"(?<!\.)\bopen\(", r"open\(", "11.1"),
    "with": (r"^\s*with\b", r"`with`|\bwith statement|\bwith open", "11.2"),
    "type hints": (r"def \w+\([^)]*\w:\s*[A-Za-z]|\)\s*->", r"type hint|annotat", None),
    "walrus": (r":=", r":=|walrus", None),
    "match statement": (r"^\s*match\s.+:\s*$", r"match statement|structural pattern", None),
}

RS = {
    "println!/format": (r"\bprintln!", r"println!", None),
    "let": (r"\blet\b", r"`let\b|\blet\b", None),
    "mut": (r"\blet mut\b|&mut\b", r"\bmut\b", None),
    "use": (r"^\s*use\s", r"`use\b|\buse\b", "2.1"),
    "String::new/read_line": (r"String::new|read_line", r"read_line|String::new", None),
    "match": (r"\bmatch\b", r"`match`|\bmatch\b", None),
    "loop": (r"\bloop\s*\{", r"`loop`|\bloop\b", None),
    "parse/trim": (r"\.(parse|trim)\(|\.parse::", r"parse|trim", None),
    "expect/unwrap": (r"\.(expect|unwrap)\(", r"expect|unwrap", None),
    "const": (r"^\s*(pub\s+)?const\s", r"`const`|\bconstant", None),
    "as casts": (r"\bas (u|i|f)\d+\b|\bas usize\b", r"\bas\b.*(cast|convert)|`as`", None),
    "tuples": (r"let \(\s*\w+\s*,", r"\btuple", None),
    "arrays": (r"\[\s*\d+\s*(,\s*\d+\s*)+\]|\[[\w:]+;\s*\d+\]", r"\barray", None),
    "fn with parameters": (r"\bfn \w+(<[^>]*>)?\([^)]+\)", r"parameter", "3.4"),
    "return types ->": (r"\)\s*->\s*", r"->|return type|return value", "3.4"),
    "if/else": (r"^\s*(\}\s*else\s*)?if\b|\bif\b.*\{", r"`if\b|\bif expression|\bif\b", "3.5"),
    "while": (r"^\s*while\b", r"`while`|\bwhile\b", "3.5"),
    "for/ranges": (r"^\s*for\b", r"`for\b|\bfor loop", "3.5"),
    ".clone()": (r"\.clone\(\)", r"clone", None),
    "references &": (r"&\w|&\s*mut\b|&\"", r"reference|borrow", "4.3"),
    "&str/slices": (r"&str\b|&\[|\[\s*\w*\s*\.\.\s*\w*\s*\]", r"slice|&str", "4.4"),
    "struct": (r"\bstruct\s+[A-Z]", r"`struct`|\bstruct\b", "5.1"),
    "#[derive]": (r"#\[derive", r"derive", None),
    "impl/methods": (r"\bimpl\b", r"`impl`|\bimpl\b|\bmethod", "5.3"),
    "enum": (r"\benum\s+[A-Z]", r"`enum`|\benum\b", "6.1"),
    "mod/pub": (r"^\s*(pub\s+)?mod\s+\w+\s*\{|\bpub\s+(fn|struct|enum)", r"`mod`|\bmodule|`pub`", "7.2"),
    "Vec": (r"\bVec<|vec!\[|Vec::new", r"\bVec\b|vector", "8.1"),
    "String methods": (
        r"\.(push_str|chars|bytes|to_uppercase|to_lowercase|split_whitespace|lines)\(",
        r"push_str|chars\(|\.chars",
        None,
    ),
    "HashMap": (r"\bHashMap\b", r"HashMap|hash map", "8.3"),
    "panic!": (r"\bpanic!", r"panic!", "9.1"),
    "Ok/Err patterns": (r"\bOk\(|\bErr\(", r"\bResult\b", None),
    "Result in a signature": (r"->\s*Result<|:\s*Result<", r"\bResult\b", "9.2"),
    "? operator": (r"\)\?[;.)\s]|\w\?[;.)]", r"`\?`|\? operator|question mark", "9.2"),
    "generics <T>": (r"<T[:,>]|<T\s*:", r"generic", None),
    "traits": (r"\btrait\s+[A-Z]|impl\s+[\w:<>]+\s+for\b", r"\btrait", "10.2"),
    "lifetimes": (r"<'a\b|&'a\b", r"lifetime", "10.3"),
    "where clause": (r"\bwhere\b\s*$|\bwhere\s+\w+:", r"`where`|where clause", None),
    "tests #[test]": (r"#\[test\]|#\[cfg\(test\)\]", r"#\[test\]|\btest\b", "11.1"),
    "assert macros": (r"\bassert(_eq|_ne)?!", r"assert", None),
    "env/fs": (r"\benv::(args|var)|\bfs::read", r"env::args|read_to_string|env::var", "12.1"),
    "Box<dyn Error>": (r"Box<dyn\s+(std::)?(error::)?Error", r"Box<dyn Error>", None),
    "eprintln!": (r"\beprintln!", r"eprintln!", "12.4"),
    "doc comments": (r"^\s*//[/!]", r"doc comment|///", "14.1"),
    "Box": (r"\bBox<|Box::new", r"\bBox\b", "15.1"),
    "Drop/Deref": (r"impl\s+(Drop|Deref)\b", r"\bDrop\b|\bDeref\b", "15.2"),
    "Rc": (r"\bRc<|Rc::", r"\bRc\b", "15.3"),
    "RefCell": (r"\bRefCell\b", r"RefCell", "15.4"),
    "Weak": (r"\bWeak<", r"\bWeak\b", None),
    "threads": (r"thread::spawn", r"thread", "16.1"),
    "channels": (r"mpsc::|channel\(", r"channel", None),
    "Mutex/Arc": (r"\bMutex\b|\bArc<|Arc::new", r"Mutex|\bArc\b", "16.3"),
    "async/await": (r"\basync\b|\.await\b", r"async|await", None),
    "dyn Trait": (r"\bdyn\s+(?!(std::)?(error::)?Error\b)[A-Z]", r"trait object|\bdyn\b", "18.2"),
    "unsafe": (r"\bunsafe\b", r"unsafe", "20.1"),
    "macro_rules!": (r"macro_rules!", r"macro", "20.4"),
    "Option<T> type": (r"\bOption<", r"`[^`]*Option<[^`]*`|\bOption\b", "6.1"),
    "Some/None": (r"\bSome\(|\bNone\b", r"`[^`]*\b(Some|None)\b[^`]*`", "6.1"),
    "if let/let else": (
        r"\bif let\b|^\s*let\s+(?!.*=\s*if\b)[^=\n]+=[^;\n]*\belse\s*\{\s*$",
        r"`if let|let\.\.\.else|`let [^`]*else",
        "6.3",
    ),
    "closures": (r"(?:[(=,]\s*|\bmove\s*)\|[^|\n]*\|", r"\bclosure|`\|[^`]*\|", "13.1"),
    ".iter()": (r"\.(iter|into_iter|iter_mut)\(\)", r"`[^`]*\b(iter|into_iter|iter_mut)\(\)[^`]*`", "13.2"),
    ".map()": (r"\.map\(", r"`[^`]*\.map\([^`]*`", "13.2"),
    ".filter()": (r"\.(filter|filter_map|flat_map)\(", r"`[^`]*\.(filter|filter_map)\([^`]*`", "13.2"),
    ".collect()": (r"\.collect(::<[^>]*>)?\(", r"`[^`]*\.collect[^`]*`", "13.2"),
    ".sum()/.count()": (
        r"\.(sum|count|product)(::<[^>]*>)?\(\)",
        r"`[^`]*\.(sum|count|product)[^`]*`",
        "13.2",
    ),
    ".max()/.min() on iterators": (
        r"\.(max|min)\(\)|\.(max_by_key|min_by_key|max_by|min_by)\(",
        r"`[^`]*\.(max|min)\(\)[^`]*`",
        "13.2",
    ),
    ".rev()": (r"\.rev\(\)", r"`[^`]*\.rev\(\)[^`]*`", "13.2"),
    ".enumerate()": (r"\.enumerate\(\)", r"`[^`]*enumerate[^`]*`|\benumerate\b", "13.2"),
    ".zip()": (r"\.zip\(", r"`[^`]*\.zip\([^`]*`", "13.2"),
    ".fold()": (r"\.fold\(", r"`[^`]*\.fold\([^`]*`", "13.2"),
    ".any()/.all()/.position()/.find()": (
        r"\.(any|all|position)\(|\.find\(\s*\|",
        r"`[^`]*\.(any|all|position|find)\([^`]*`",
        "13.2",
    ),  # str::find(' ') is not the iterator method
    ".take()/.skip()": (
        r"\.(take|skip|step_by|chain|peekable|windows|chunks)\(",
        r"`[^`]*\.(take|skip|step_by|windows|chunks)\([^`]*`",
        "13.2",
    ),
}

# Early uses that are deliberate and explained right where they appear (lesson, item prefix, concept, why).
ALLOW = {
    "py": [
        ("1.1", "1.1c", "input()", "starter hands you the line, with a note that lesson 1.3 explains it"),
        ("1.1", "1.1c", "int()/float()", "same starter line"),
        ("1.2", "1.2c", "input()", "starter hands you the lines, with a note that lesson 1.3 explains them"),
        ("1.2", "1.2c", "int()/float()", "same starter lines"),
    ],
    "rs": [],
}
TABLE = PY if COURSE == "py" else RS
LANG = "python" if COURSE == "py" else "rust"

s = open(PATH, encoding="utf-8").read()
t = '<script type="application/json" id="pycc-content">'
a = s.index(t) + len(t)
C = json.loads(s[a : s.index("</script>", a)])
MODS = [
    {
        "n": m.get("n"),
        "id": m.get("id") or m.get("n"),
        "items": [
            [
                i["id"],
                i["t"],
                [[e.get("id") or i["id"] + "abcd"[k], e.get("p") or ""] for k, e in enumerate(i["ex"])],
            ]
            for i in m["items"]
        ],
    }
    for m in coursepage.read(PATH)[2]
]
ORDER, POS, PROMPT, CHAP_END = [], {}, {}, {}
for mod in MODS:
    for lid, title, exs in mod["items"]:
        POS[lid] = len(ORDER)
        ORDER.append((lid, title))
        for eid, p in exs:
            PROMPT[eid] = (lid, p)
    CHAP_END[mod["id"]] = len(ORDER) - 1

AHEAD = re.compile(
    r"(chapter|lesson|module|track)\s+[A-Z]?\d|\blater\b|\bcomes? (in|later)|\bwill (cover|meet|see|learn)|\bfor now\b|\bnext (lesson|chapter)",
    re.I,
)


def prose(lid):
    d = C["deep"].get(lid) or {}
    txt = " ".join(d.get("idea", []) + d.get("how", []))
    sents = re.split(r"(?<=[.!?])\s+", txt)
    return " ".join(x for x in sents if not AHEAD.search(x))


def strip_code(code):
    code = re.sub(r"^(>>>|\.\.\.) ?", "", code, flags=re.M)
    if LANG == "python":
        code = re.sub(r"(?m)#.*$", "", code)
        code = re.sub(r'"""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'', '""', code)
        code = re.sub(r'(?<![\w])(f?)"(\\.|[^"\\\n])*"', lambda mm: mm.group(1) + '""', code)
        code = re.sub(r"(?<![\w])(f?)'(\\.|[^'\\\n])*'", lambda mm: mm.group(1) + "''", code)
    else:
        code = re.sub(r"(?m)//(?![/!]).*$", "", code)
        code = re.sub(r'"(\\.|[^"\\])*"', '""', code)
    return code


def fstring_keep(code):
    """f-string braces matter for format specs; keep a version with f-strings intact."""
    return re.sub(r"(?m)#.*$", "", code) if LANG == "python" else code


INTRO = {}
for name, (_, prx, pin) in TABLE.items():
    if pin:
        INTRO[name] = POS[pin]
        continue
    for k, (lid, _) in enumerate(ORDER):
        if re.search(prx, prose(lid)):
            INTRO[name] = k
            break


# Rust follows the Book: a sentence that shows code and explains it introduces it, even when it adds
# "chapter 4 covers this properly". For Rust, keep sentences with code in backticks; drop only
# sentences that point ahead without showing anything.
def prose_rs(lid):
    d = C["deep"].get(lid) or {}
    sents = re.split(r"(?<=[.!?])\s+", " ".join(d.get("idea", []) + d.get("how", [])))
    return " ".join(x for x in sents if "`" in x or not AHEAD.search(x))


# Concepts that lessons only mention in passing before their real lesson: the pin alone counts.
STRICT_RS = {"Some/None", "Option<T> type", "closures", "unsafe", "if let/let else"}

if COURSE == "rs":
    INTRO = {}
    for name, (crx, _, pin) in TABLE.items():
        INTRO[name] = POS[pin] if pin else 10**9
        if name in STRICT_RS:
            continue
        for k, (lid, _) in enumerate(ORDER):
            if k >= INTRO[name]:
                break
            snippets = "\n".join(re.findall(r"`([^`]+)`", prose_rs(lid)))
            if re.search(crx, snippets, re.M):
                INTRO[name] = k
                break
        if INTRO[name] == 10**9:
            del INTRO[name]

if os.environ.get("DUMP_INTRO"):
    print(json.dumps({name: ORDER[k][0] for name, k in INTRO.items()}))
    sys.exit(0)

# Practice starters whose signature is explained in a comment ("written for you") may use the
# signature's pieces before their own lesson: fn parameters, ->, pub, &str, Option, Result.
SIG = {
    "fn with parameters",
    "return types ->",
    "mod/pub",
    "&str/slices",
    "references &",
    "Option<T> type",
    "Result in a signature",
    "generics <T>",
}
EXPLAINED_SIG = set()
for eid, g in C["grade"].items():
    if "written for you" in (g.get("starter") or "").lower():
        EXPLAINED_SIG.add(eid)

if SHOW_MAP:
    for name in TABLE:
        k = INTRO.get(name)
        print(
            f"{name:24} introduced in {ORDER[k][0] + ' ' + ORDER[k][1] if k is not None else 'NEVER (no lesson explains it)'}"
        )
    sys.exit(0)


def items():
    for k, (lid, _title) in enumerate(ORDER):
        L = C["lessons"].get(lid) or {}
        d = C["deep"].get(lid) or {}
        e = L.get("example")
        if e and e.get("lang", LANG) == LANG:
            yield k, lid, "first example", e.get("code", "")
        for n, x in enumerate(d.get("examples", [])):
            if x.get("lang", LANG) == LANG:
                yield k, lid, f"worked example {n + 2}", x.get("code", "")
            ch = x.get("check") or {}
            snippets = re.findall(r"`([^`]+)`", ch.get("q", "") + " " + " ".join(ch.get("options", [])))
            if snippets:
                yield k, lid, f"worked example {n + 2} quick check", "\n".join(snippets)
        for n, q in enumerate(C["checks"].get(lid, [])):
            code = (q.get("code") or "") + "\n" + "\n".join(re.findall(r"`([^`]+)`", q.get("q", "")))
            yield k, lid, f"transfer check {n + 1}", code
        for eid, ex in (L.get("exercises") or {}).items():
            if (ex.get("lang") or LANG) != LANG:
                continue
            yield k, lid, f"{eid} model answer", ex.get("solution") or ""
            hs = "\n".join(re.findall(r"`([^`]+)`", " ".join(ex.get("hints", []))))
            if hs:
                yield k, lid, f"{eid} hints", hs
            g = C["grade"].get(eid) or {}
            if g.get("starter"):
                yield k, lid, f"{eid} starter", g["starter"]
            p = PROMPT.get(eid, (None, ""))[1]
            ps = "\n".join(re.findall(r"`([^`]+)`", p))
            if ps:
                yield k, lid, f"{eid} prompt", ps
    for cid, qs in C.get("quiz", {}).items():
        key = next(
            (
                mid
                for mid in CHAP_END
                if mid.lower().lstrip("c0") == cid.lower().lstrip("c0") or mid.lower() == cid.lower()
            ),
            None,
        )
        if key is None:
            continue
        k = CHAP_END[key]
        for q in qs:
            yield k, ORDER[k][0], f"chapter quiz {q.get('id', '')}", (q.get("code") or "")


KW = {"keyword arguments", "print sep/end", "default parameters"}
SEEN_PROSE = [""]
for k0 in range(len(ORDER)):
    SEEN_PROSE.append(SEEN_PROSE[-1] + " " + prose(ORDER[k0][0]))


def sig_only(code, name):
    """True when the concept appears only in fn signature lines (which the starter hands over)."""
    crx = TABLE[name][0]
    body = "\n".join(ln for ln in strip_code(code).split("\n") if not re.match(r"\s*(pub\s+)?fn\s", ln))
    return not re.search(crx, body, re.M)


def kw_explained(code, k):
    names = set(re.findall(r"\b(\w+)=(?!=)", code))
    return names and all(re.search(r"\b" + n + r"=", SEEN_PROSE[k + 1]) for n in names)


rows = []
code_of = {}  # (lesson, item) -> its code, for --show
for k, lid, kind, code in items():
    if not code.strip():
        continue
    code_of[(lid, kind)] = code
    plain = strip_code(code)
    keepf = fstring_keep(code)
    for name, (crx, _, _) in TABLE.items():
        src = keepf if name in ("f-strings", "format specs") else plain
        if re.search(crx, src, re.M) and INTRO.get(name, 10**9) > k:
            if name in KW and kw_explained(src, k):
                continue
            eid0 = kind.split(" ")[0]
            if (
                name in SIG
                and eid0 in EXPLAINED_SIG
                and (kind.endswith("starter") or (kind.endswith("model answer") and sig_only(code, name)))
            ):
                continue
            where = ORDER[INTRO[name]][0] if name in INTRO else "never"
            why = next(
                (w for (al, ai, ac, w) in ALLOW[COURSE] if al == lid and kind.startswith(ai) and ac == name),
                None,
            )
            rows.append({"lesson": lid, "item": kind, "concept": name, "introduced": where, "allowed": why})

seen = set()
out = []
for r in rows:
    key = (r["lesson"], r["item"], r["concept"])
    if key in seen:
        continue
    seen.add(key)
    out.append(r)
if "--json" in sys.argv:
    json.dump(out, open(sys.argv[sys.argv.index("--json") + 1], "w"), indent=1)
allowed = [r for r in out if r.get("allowed")]
out = [r for r in out if not r.get("allowed")]
if allowed:
    print("Explained where used (allowed):")
    for r in allowed:
        print(f"  {r['lesson']:6} {r['item']:28} {r['concept']}: {r['allowed']}")
    print()
by = {}
for r in out:
    by.setdefault((r["lesson"], r["item"]), []).append(f"{r['concept']} (introduced {r['introduced']})")


def using_lines(code, concepts):
    """The lines of `code` that match each concept's pattern, as '[concept] line'."""
    found = []
    for name in concepts:
        pattern = TABLE[name][0]
        searched = fstring_keep(code) if name in ("f-strings", "format specs") else strip_code(code)
        for raw, line in zip(code.split("\n"), searched.split("\n"), strict=False):
            if re.search(pattern, line):
                found.append(f"      [{name}] {raw.strip()[:110]}")
    return list(dict.fromkeys(found))


for (lid, item), cs in by.items():
    print(f"{lid:6} {item:32} | " + "; ".join(cs))
    if SHOW_LINES:
        concepts = [r["concept"] for r in out if (r["lesson"], r["item"]) == (lid, item)]
        print("\n".join(using_lines(code_of[(lid, item)], concepts)))
print(f"\n{len(out)} early uses in {len(by)} items")
sys.exit(1 if out else 0)
