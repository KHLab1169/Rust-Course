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

import argparse
import json
import re
import sys
from dataclasses import dataclass, field

from . import coursepage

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
TABLES = {"py": PY, "rs": RS}

# Sentences that only point ahead ("chapter 8 covers this") don't introduce anything.
POINTS_AHEAD = re.compile(
    r"(chapter|lesson|module|track)\s+[A-Z]?\d|\blater\b|\bcomes? (in|later)|\bwill (cover|meet|see|learn)|\bfor now\b|\bnext (lesson|chapter)",
    re.I,
)

# Rust: concepts that lessons only mention in passing before their real lesson; the pin alone counts.
STRICT_RS = {"Some/None", "Option<T> type", "closures", "unsafe", "if let/let else"}

# Practice starters whose signature is explained in a comment ("written for you") may use the
# signature's pieces before their own lesson: fn parameters, ->, pub, &str, Option, Result.
SIGNATURE_CONCEPTS = {
    "fn with parameters",
    "return types ->",
    "mod/pub",
    "&str/slices",
    "references &",
    "Option<T> type",
    "Result in a signature",
    "generics <T>",
}

# Keyword arguments are fine early when the prose so far has already shown each name=.
KEYWORD_CONCEPTS = {"keyword arguments", "print sep/end", "default parameters"}

# Concepts whose pattern needs the f-string braces, which strip_code would blank out.
FSTRING_CONCEPTS = ("f-strings", "format specs")

NEVER = 10**9  # position of a concept no lesson introduces


@dataclass
class Lesson:
    id: str
    title: str


@dataclass
class Course:
    """One built page, read for the audit: its content and its lessons in course order."""

    code: str  # "py" or "rs"
    content: dict
    order: list[Lesson] = field(default_factory=list)
    position: dict[str, int] = field(default_factory=dict)  # lesson id -> index in order
    prompt: dict[str, str] = field(default_factory=dict)  # exercise id -> its practice prompt
    chapter_end: dict[str, int] = field(default_factory=dict)  # chapter id -> its last lesson's index

    @classmethod
    def load(cls, page_path, code):
        """Read a built page (index.html or build/page.html) for the "py" or "rs" table."""
        _, content, modules = coursepage.read(page_path)
        course = cls(code, content)
        for module in modules:
            for item in module["items"]:
                course.position[item["id"]] = len(course.order)
                course.order.append(Lesson(item["id"], item["t"]))
                for k, exercise in enumerate(item["ex"]):
                    course.prompt[exercise.get("id") or item["id"] + "abcd"[k]] = exercise.get("p") or ""
            course.chapter_end[module.get("id") or module.get("n")] = len(course.order) - 1
        return course

    @property
    def table(self):
        return TABLES[self.code]

    @property
    def lang(self):
        return "python" if self.code == "py" else "rust"

    def prose_sentences(self, lesson_id):
        deep = self.content["deep"].get(lesson_id) or {}
        return re.split(r"(?<=[.!?])\s+", " ".join(deep.get("idea", []) + deep.get("how", [])))

    def prose(self, lesson_id):
        """A lesson's explaining text (idea and how-to), without sentences that only point ahead."""
        return " ".join(x for x in self.prose_sentences(lesson_id) if not POINTS_AHEAD.search(x))

    def prose_rs(self, lesson_id):
        """Rust follows the Book: a sentence that shows code and explains it introduces it, even when
        it adds "chapter 4 covers this properly". Keep sentences with code in backticks; drop only
        sentences that point ahead without showing anything."""
        return " ".join(x for x in self.prose_sentences(lesson_id) if "`" in x or not POINTS_AHEAD.search(x))

    def strip_code(self, code):
        """Code without prompts, comments and string contents, so only real uses match."""
        code = re.sub(r"^(>>>|\.\.\.) ?", "", code, flags=re.M)
        if self.lang == "python":
            code = re.sub(r"(?m)#.*$", "", code)
            code = re.sub(r'"""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'', '""', code)
            code = re.sub(r'(?<![\w])(f?)"(\\.|[^"\\\n])*"', lambda mm: mm.group(1) + '""', code)
            code = re.sub(r"(?<![\w])(f?)'(\\.|[^'\\\n])*'", lambda mm: mm.group(1) + "''", code)
        else:
            code = re.sub(r"(?m)//(?![/!]).*$", "", code)
            code = re.sub(r'"(\\.|[^"\\])*"', '""', code)
        return code

    def keep_fstrings(self, code):
        """Code without comments but with f-strings intact: their braces matter for format specs."""
        return re.sub(r"(?m)#.*$", "", code) if self.lang == "python" else code

    def searched_text(self, code, concept):
        return self.keep_fstrings(code) if concept in FSTRING_CONCEPTS else self.strip_code(code)


def introductions(course):
    """Where each concept is introduced: {concept: index in course.order}. Concepts no lesson
    introduces are left out."""
    intro = {}
    if course.code == "py":
        for name, (_, prose_pattern, pin) in course.table.items():
            if pin:
                intro[name] = course.position[pin]
                continue
            for k, lesson in enumerate(course.order):
                if re.search(prose_pattern, course.prose(lesson.id)):
                    intro[name] = k
                    break
        return intro
    for name, (code_pattern, _, pin) in course.table.items():
        intro[name] = course.position[pin] if pin else NEVER
        if name in STRICT_RS:
            continue
        for k, lesson in enumerate(course.order):
            if k >= intro[name]:
                break
            snippets = "\n".join(re.findall(r"`([^`]+)`", course.prose_rs(lesson.id)))
            if re.search(code_pattern, snippets, re.M):
                intro[name] = k
                break
        if intro[name] == NEVER:
            del intro[name]
    return intro


def introduction_lessons(course):
    """{concept: lesson id} where each concept is introduced; tools.derive uses this."""
    return {name: course.order[k].id for name, k in introductions(course).items()}


def backticked(text):
    return re.findall(r"`([^`]+)`", text)


def content_items(course):
    """Every piece of content with code in it, in course order: (lesson index, lesson id, what it
    is, code). Code in prose (hints, prompts, quick checks) is what the text puts in backticks."""
    content = course.content
    for k, lesson in enumerate(course.order):
        lid = lesson.id
        page_lesson = content["lessons"].get(lid) or {}
        deep = content["deep"].get(lid) or {}
        first = page_lesson.get("example")
        if first and first.get("lang", course.lang) == course.lang:
            yield k, lid, "first example", first.get("code", "")
        for n, example in enumerate(deep.get("examples", [])):
            if example.get("lang", course.lang) == course.lang:
                yield k, lid, f"worked example {n + 2}", example.get("code", "")
            check = example.get("check") or {}
            snippets = backticked(check.get("q", "") + " " + " ".join(check.get("options", [])))
            if snippets:
                yield k, lid, f"worked example {n + 2} quick check", "\n".join(snippets)
        for n, check in enumerate(content["checks"].get(lid, [])):
            code = (check.get("code") or "") + "\n" + "\n".join(backticked(check.get("q", "")))
            yield k, lid, f"transfer check {n + 1}", code
        for eid, exercise in (page_lesson.get("exercises") or {}).items():
            if (exercise.get("lang") or course.lang) != course.lang:
                continue
            yield k, lid, f"{eid} model answer", exercise.get("solution") or ""
            hints = "\n".join(backticked(" ".join(exercise.get("hints", []))))
            if hints:
                yield k, lid, f"{eid} hints", hints
            grade = content["grade"].get(eid) or {}
            if grade.get("starter"):
                yield k, lid, f"{eid} starter", grade["starter"]
            prompt = "\n".join(backticked(course.prompt.get(eid, "")))
            if prompt:
                yield k, lid, f"{eid} prompt", prompt
    for quiz_id, questions in content.get("quiz", {}).items():
        chapter = next(
            (
                mid
                for mid in course.chapter_end
                if mid.lower().lstrip("c0") == quiz_id.lower().lstrip("c0") or mid.lower() == quiz_id.lower()
            ),
            None,
        )
        if chapter is None:
            continue
        k = course.chapter_end[chapter]
        for q in questions:
            yield k, course.order[k].id, f"chapter quiz {q.get('id', '')}", (q.get("code") or "")


def find_early_uses(course, intro):
    """Every use of a concept before the lesson that introduces it, once per (lesson, item, concept),
    as dicts; "allowed" holds the reason when ALLOW lists it. Also returns each item's code."""
    explained_signature = {
        eid
        for eid, g in course.content["grade"].items()
        if "written for you" in (g.get("starter") or "").lower()
    }
    prose_so_far = [""]  # prose_so_far[k + 1]: all lesson prose up to lesson k
    for lesson in course.order:
        prose_so_far.append(prose_so_far[-1] + " " + course.prose(lesson.id))

    def keywords_explained(code, k):
        names = set(re.findall(r"\b(\w+)=(?!=)", code))
        return names and all(re.search(r"\b" + n + r"=", prose_so_far[k + 1]) for n in names)

    def only_in_signatures(code, concept):
        """True when the concept appears only in fn signature lines (which the starter hands over)."""
        lines = course.strip_code(code).split("\n")
        body = "\n".join(ln for ln in lines if not re.match(r"\s*(pub\s+)?fn\s", ln))
        return not re.search(course.table[concept][0], body, re.M)

    found, seen, code_of = [], set(), {}
    for k, lid, item, code in content_items(course):
        if not code.strip():
            continue
        code_of[(lid, item)] = code
        for name, (code_pattern, _, _) in course.table.items():
            searched = course.searched_text(code, name)
            if not re.search(code_pattern, searched, re.M) or intro.get(name, NEVER) <= k:
                continue
            if name in KEYWORD_CONCEPTS and keywords_explained(searched, k):
                continue
            exercise_id = item.split(" ")[0]
            if (
                name in SIGNATURE_CONCEPTS
                and exercise_id in explained_signature
                and (
                    item.endswith("starter")
                    or (item.endswith("model answer") and only_in_signatures(code, name))
                )
            ):
                continue
            if (lid, item, name) in seen:
                continue
            seen.add((lid, item, name))
            where = course.order[intro[name]].id if name in intro else "never"
            why = next(
                (
                    w
                    for (al, ai, ac, w) in ALLOW[course.code]
                    if al == lid and item.startswith(ai) and ac == name
                ),
                None,
            )
            found.append({"lesson": lid, "item": item, "concept": name, "introduced": where, "allowed": why})
    return found, code_of


def using_lines(course, code, concepts):
    """The lines of `code` that match each concept's pattern, as '[concept] line'."""
    found = []
    for name in concepts:
        searched = course.searched_text(code, name)
        for raw, line in zip(code.split("\n"), searched.split("\n"), strict=False):
            if re.search(course.table[name][0], line):
                found.append(f"      [{name}] {raw.strip()[:110]}")
    return list(dict.fromkeys(found))


def print_map(course, intro):
    for name in course.table:
        k = intro.get(name)
        where = (
            course.order[k].id + " " + course.order[k].title
            if k is not None
            else "NEVER (no lesson explains it)"
        )
        print(f"{name:24} introduced in {where}")


def print_report(course, found, code_of, show_lines):
    """Print the allowed uses, then the early uses grouped by item. Returns how many early uses."""
    allowed = [r for r in found if r["allowed"]]
    early = [r for r in found if not r["allowed"]]
    if allowed:
        print("Explained where used (allowed):")
        for r in allowed:
            print(f"  {r['lesson']:6} {r['item']:28} {r['concept']}: {r['allowed']}")
        print()
    by_item: dict[tuple[str, str], list[str]] = {}
    for r in early:
        by_item.setdefault((r["lesson"], r["item"]), []).append(
            f"{r['concept']} (introduced {r['introduced']})"
        )
    for (lid, item), uses in by_item.items():
        print(f"{lid:6} {item:32} | " + "; ".join(uses))
        if show_lines:
            concepts = [r["concept"] for r in early if (r["lesson"], r["item"]) == (lid, item)]
            print("\n".join(using_lines(course, code_of[(lid, item)], concepts)))
    print(f"\n{len(early)} early uses in {len(by_item)} items")
    return len(early)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Is anything used before the course has introduced it?")
    parser.add_argument("page", help="the built page, index.html")
    parser.add_argument("course", choices=sorted(TABLES), help="which concept table to use")
    parser.add_argument("--map", action="store_true", help="print where each concept is introduced")
    parser.add_argument("--show", action="store_true", help="under each finding, print the lines that use it")
    parser.add_argument("--json", metavar="OUT", help="also write every finding, allowed ones included, here")
    args = parser.parse_args(argv)
    course = Course.load(args.page, args.course)
    intro = introductions(course)
    if args.map:
        print_map(course, intro)
        return 0
    found, code_of = find_early_uses(course, intro)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as out:
            json.dump(found, out, indent=1)
    return 1 if print_report(course, found, code_of, args.show) else 0


if __name__ == "__main__":
    sys.exit(main())
