"""Lessons kept as folders of real files: the lesson format described in lessons/README.md.

    uv run python -m tools.lessons convert c1                     # move a chapter from page/data/ into lessons/
    uv run python -m tools.lessons compare old.html index.html    # do two built pages hold the same course?

The build and the other tools never read lessons/ themselves. coursepage.load_data() assembles
page/data/<name>.json together with the lesson folders, and coursepage.save_data() splits the result
again: a tool that changes a lesson's hand-written content is stopped (edit the folder instead), and
generated data (Find the bug, Write the tests) goes to the exercise's generated.json.

The folders are read without running anything in them: tests.py files are parsed with ast.
This file is the same in both course repositories.
"""

import argparse
import ast
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LESSONS = ROOT / "lessons"
DATA = ROOT / "page" / "data"
TRACKS = ("track1", "track2", "track3")
CONTENT_SECTIONS = ("lessons", "deep", "checks", "grade", "chk", "quiz", "recaps")
GENERATED = ("bug", "bugLine", "mutants")  # written by tools.content.practice, never by hand
# Example and answer files: their extension says which language the page should colour them as.
EXTENSIONS = {
    "python": ".py",
    "pycon": ".pycon",
    "rust": ".rs",
    "bash": ".sh",
    "text": ".txt",
    "toml": ".toml",
    "yaml": ".yaml",
    "xml": ".xml",
    "sql": ".sql",
    "dockerfile": ".dockerfile",
    "markdown": ".md",
    "ini": ".ini",
}
LANGUAGES = {ext: lang for lang, ext in EXTENSIONS.items()}
LESSON_SECTIONS = [("idea", "Idea"), ("how", "How"), ("mistakes", "Common mistakes"), ("keys", "Key points")]
BULLETED = {"how", "keys"}  # written as "- " lists; the rest as paragraphs


class FormatError(Exception):
    """A lesson folder that doesn't follow lessons/README.md."""


def case(name, **options):
    """Marks a function in tests.py as one graded case. Only read by this module (with ast); it's
    importable so that the test files are ordinary Python that Ruff can check."""

    def mark(function):
        return function

    return mark


# ---------------------------------------------------------------- small helpers
def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")[:48].strip("-")


def read(path: pathlib.Path, exact: bool = False) -> str:
    """A file's text. exact keeps "\\r\\n" as it is (what a program prints, such as a CSV file, can
    contain it; .gitattributes keeps git from changing it), where Python would read it as "\\n"."""
    with open(path, encoding="utf-8", newline="" if exact else None) as f:
        return f.read()


def read_json(path: pathlib.Path):
    return json.loads(read(path))


def write(path: pathlib.Path, text: str) -> None:
    """Write text exactly as given: example and answer files keep whether they end with a newline."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def write_json(path: pathlib.Path, obj) -> None:
    write(path, json.dumps(obj, ensure_ascii=False, indent=2) + "\n")


def one_line(text: str, where: str) -> str:
    if "\n" in text:
        raise FormatError(f"{where}: prose must not contain line breaks: {text[:60]!r}")
    return text


# ---------------------------------------------------------------- Markdown
def md_sections(text: str, where: str):
    """(title from the "# " line, text before the first "## ", {heading: body}) of a Markdown file."""
    title, current = None, None
    intro: list[str] = []
    sections: dict[str, list[str]] = {}
    for line in text.split("\n"):
        if line.startswith("# ") and title is None and current is None and not intro:
            title = line[2:].strip()
        elif line.startswith("## "):
            current = line[3:].strip()
            if current in sections:
                raise FormatError(f"{where}: section '{current}' appears twice")
            sections[current] = []
        elif current is None:
            intro.append(line)
        else:
            sections[current].append(line)
    if title is None:
        raise FormatError(f"{where}: must start with a '# ' title line")
    return title, "\n".join(intro), {k: "\n".join(v) for k, v in sections.items()}


def md_items(body: str) -> list[str]:
    """A section's items: one per "- " bullet, or one per paragraph. Lines of one item are joined
    with spaces, so wrapping a long paragraph in an editor changes nothing."""
    lines = body.strip("\n").split("\n")
    if any(line.startswith("- ") for line in lines):
        items = []
        for line in lines:
            if line.startswith("- "):
                items.append(line[2:].strip())
            elif line.strip():
                if not items:
                    raise FormatError(f"text before the first bullet: {line[:60]!r}")
                items[-1] += " " + line.strip()
        return items
    paragraphs, current = [], []
    for line in lines + [""]:
        if line.strip():
            current.append(line.strip())
        elif current:
            paragraphs.append(" ".join(current))
            current = []
    return paragraphs


def md_write_items(items: list[str], bulleted: bool, where: str) -> str:
    for item in items:
        one_line(item, where)
        if not item.strip() or item != item.strip() or (not bulleted and item.startswith("- ")):
            # md_items() would read these back differently: dropped, trimmed, or as a list.
            raise FormatError(f"{where}: can't be written as Markdown as it is: {item[:60]!r}")
    return "\n".join(f"- {item}" for item in items) if bulleted else "\n\n".join(items)


def md_verbatim(body: str) -> str:
    """A block kept exactly as written, line breaks included (an exercise's prompt, which the page shows
    with its own paragraphs and "- " lists). Only the blank lines around it are dropped."""
    return body.strip("\n")


def md_write_verbatim(text: str, where: str) -> str:
    lines = text.split("\n")
    if text != text.strip("\n") or any(line.startswith("#") for line in lines):
        raise FormatError(f"{where}: can't be written as a Markdown block as it is: {text[:60]!r}")
    return text


def md_text(body: str) -> str:
    """A section that holds one paragraph."""
    items = md_items(body)
    if len(items) != 1:
        raise FormatError(f"expected one paragraph, found {len(items)}: {body[:80]!r}")
    return items[0]


# ---------------------------------------------------------------- tests.py
def parse_tests(path: pathlib.Path) -> list[dict]:
    """The graded cases in a tests.py: [{"name", <options>..., "check"}] in file order."""
    source = read(path)
    lines = source.split("\n")
    cases = []
    for node in ast.parse(source, filename=str(path)).body:
        if not isinstance(node, ast.FunctionDef):
            continue
        marks = [
            d
            for d in node.decorator_list
            if isinstance(d, ast.Call) and isinstance(d.func, ast.Name) and d.func.id == "case"
        ]
        if len(marks) != 1 or len(marks[0].args) != 1:
            raise FormatError(f"{path}:{node.lineno}: each test needs exactly one @case(name, ...)")
        mark = marks[0]
        entry = {"name": ast.literal_eval(mark.args[0])}
        for keyword in mark.keywords:
            if keyword.arg in (None, "name", "check"):
                raise FormatError(f"{path}:{node.lineno}: @case can't take {keyword.arg or '**'}")
            entry[keyword.arg] = ast.literal_eval(keyword.value)
        body = []
        for line in lines[node.lineno : node.end_lineno]:
            if line and not line.startswith("    "):
                raise FormatError(f"{path}: the body of {node.name} must be indented by four spaces")
            body.append(line[4:])
        entry["check"] = "\n".join(body).strip("\n") + "\n"
        cases.append(entry)
    if not cases:
        raise FormatError(f"{path}: no @case tests")
    return cases


def write_tests(path: pathlib.Path, eid: str, title: str, cases: list[dict]) -> None:
    out = [
        f'"""Hidden tests for exercise {eid}, "{title}".',
        "",
        "Each function is one graded case: @case gives its name and input, and the body is the check. The",
        "course's grader runs the body with the learner's names in scope, plus out, ns, capture, rerun and",
        'code (see lessons/README.md). The functions are never called here."""',
        "",
        "from tools.lessons import case",
    ]
    names = set()
    for entry in cases:
        options = "".join(f", {k}={v!r}" for k, v in entry.items() if k not in ("name", "check"))
        function = "test_" + (slug(entry["name"]).replace("-", "_") or "case")
        while function in names:
            function += "_"
        names.add(function)
        body = "\n".join(("    " + line) if line else "" for line in entry["check"].rstrip("\n").split("\n"))
        out += ["", "", f"@case({entry['name']!r}{options})", f"def {function}():", body]
    write(path, "\n".join(out) + "\n")


RUST_TESTS_HEADER = [
    '//! Hidden tests for exercise {eid}, "{title}".',
    "//!",
    "//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the",
    "//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case",
    "//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of",
    "//! its [pattern, message] pairs (see lessons/README.md).",
]


def write_tests_rs(path: pathlib.Path, eid: str, title: str, grade: dict) -> None:
    """The Rust course's tests.rs: grade["prelude"] (if any), then one function per case."""
    out = [line.format(eid=eid, title=title) for line in RUST_TESTS_HEADER]
    if "prelude" in grade:
        if grade["prelude"] != grade["prelude"].strip("\n") or "\n///" in "\n" + grade["prelude"]:
            raise FormatError(f"exercise {eid}: its tests' shared code can't be written as it is")
        out += ["", grade["prelude"]]
    for n, entry in enumerate(grade["cases"], start=1):
        if set(entry) - {"name", "body", "attrs", "forbid"} or "\n" in entry["name"] + entry.get("attrs", ""):
            raise FormatError(f"exercise {eid}: case {entry['name']!r} can't be written as it is")
        out += ["", f"/// {entry['name']}"]
        if "forbid" in entry:
            out.append("// forbid: " + json.dumps(entry["forbid"], ensure_ascii=False))
            continue
        if "body" not in entry:
            raise FormatError(f"exercise {eid}: case {entry['name']!r} has neither a body nor forbid")
        out.append("#[test]")
        if "attrs" in entry:
            out.append(entry["attrs"])
        out.append(f"fn case_{n:02d}() {{")
        out += (
            [("    " + line) if line else "" for line in entry["body"].split("\n")] if entry["body"] else []
        )
        out.append("}")
    write(path, "\n".join(out) + "\n")


def parse_tests_rs(path: pathlib.Path):
    """(shared code or None, [{"name", "body" or "forbid", "attrs"?}]) of a tests.rs."""
    lines = read(path).split("\n")
    while lines and lines[0].startswith("//!"):
        lines.pop(0)
    marks = [i for i, line in enumerate(lines) if line.startswith("/// ")]
    if not marks:
        raise FormatError(f"{path}: no cases (each starts with a /// line naming it)")
    prelude = "\n".join(lines[: marks[0]]).strip("\n")
    cases = []
    for start, end in zip(marks, marks[1:] + [len(lines)], strict=True):
        block = lines[start:end]
        while block and block[-1] == "":
            block.pop()
        entry = {"name": block[0][4:]}
        rest = block[1:]
        if rest and rest[0].startswith("// forbid: "):
            entry["forbid"] = json.loads(rest[0][len("// forbid: ") :])
            if len(rest) != 1:
                raise FormatError(f"{path}: a forbid case is one line: {entry['name']!r}")
        else:
            if not rest or rest[0] != "#[test]" or rest[-1] != "}":
                raise FormatError(f"{path}: case {entry['name']!r} should be #[test], fn ... {{, body, }}")
            rest = rest[1:-1]
            if rest and not rest[0].startswith("fn "):
                entry["attrs"] = rest.pop(0)
            if not rest or not rest[0].startswith("fn "):
                raise FormatError(f"{path}: case {entry['name']!r} has no fn line")
            body = rest[1:]
            if any(line and not line.startswith("    ") for line in body):
                raise FormatError(f"{path}: the body of {entry['name']!r} must be indented by four spaces")
            entry = {"name": entry["name"], "body": "\n".join(line[4:] for line in body)} | (
                {"attrs": entry["attrs"]} if "attrs" in entry else {}
            )
        cases.append(entry)
    return (prelude or None), cases


def rust_grader():
    """The Rust course's rsgrade.py (at the repository root, where the local server uses it too)."""
    import importlib.util

    spec = importlib.util.spec_from_file_location("rsgrade", ROOT / "rsgrade.py")
    assert spec is not None and spec.loader is not None, "rsgrade.py is missing"
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# ---------------------------------------------------------------- reading a chapter
def chapter_folders():
    """Every chapter folder under lessons/: (track, folder)."""
    for track in TRACKS:
        for folder in sorted((LESSONS / track).glob("*/chapter.json")) if (LESSONS / track).is_dir() else []:
            yield track, folder.parent


def find(folder: pathlib.Path, meta_name: str) -> dict:
    """{id: folder} for the subfolders of folder that hold meta_name (lesson.json or exercise.json)."""
    found = {}
    for meta in sorted(folder.glob(f"*/{meta_name}")):
        ident = read_json(meta)["id"]
        if ident in found:
            raise FormatError(f"{meta}: id {ident} is used twice")
        found[ident] = meta.parent
    return found


def in_order(found: dict, order: list, where: str) -> list:
    if sorted(found) != sorted(order):
        raise FormatError(f"{where}: the listed order {order} doesn't match the folders {sorted(found)}")
    return [found[ident] for ident in order]


def code_file(folder: pathlib.Path, stem: str):
    """(language, text) of folder/<stem>.<ext>, or None."""
    hits = [p for p in folder.glob(f"{stem}.*") if p.suffix in LANGUAGES]
    if len(hits) > 1:
        raise FormatError(f"{folder}: more than one {stem} file")
    return (LANGUAGES[hits[0].suffix], read(hits[0])) if hits else None


def read_example(folder: pathlib.Path, stem: str, title: str, note: str, deep: bool) -> dict:
    lang, code = code_file(folder, stem) or (None, None)
    if lang is None:
        raise FormatError(f"{folder}: {stem} is in examples.md but has no {stem}.<ext> file")
    example = {"lang": lang, "title": title} if deep else {"title": title, "lang": lang}
    example |= {"code": code, "note": note}
    if (folder / f"{stem}.out").exists():
        example["output"] = read(folder / f"{stem}.out", exact=True)
    elif (folder / f"{stem}.sample.out").exists():  # output that differs from run to run
        example["output"] = read(folder / f"{stem}.sample.out", exact=True)
        example["sample"] = True
    if (folder / f"{stem}.in").exists():
        example["stdin"] = read(folder / f"{stem}.in", exact=True)
    labels = read_json(folder / "labels.json") if (folder / "labels.json").exists() else {}
    if stem in labels:  # what the output is called, when it isn't the program's own ("Compiler output")
        example["label"] = labels[stem]
    steps = read_json(folder / "steps.json") if (folder / "steps.json").exists() else {}
    if stem in steps:  # an ownership timeline the page lets the learner step through
        example["steps"] = checked_steps(steps[stem], code or "", f"{folder / 'steps.json'}: {stem}")
    return example


STEP_STATES = {"owner", "copy", "moved", "ref", "mut-ref", "ended", "dropped"}


def checked_steps(steps: object, code: str, where: str) -> list:
    """The steps of one example's timeline, after checking their shape against the code they walk through."""
    if not isinstance(steps, list) or len(steps) < 2:
        raise FormatError(f"{where}: a timeline is a list of at least two steps")
    lines = code.count("\n") + 1
    for n, step in enumerate(steps, start=1):
        at = f"{where}, step {n}"
        if not isinstance(step, dict) or set(step) != {"line", "note", "vars"}:
            raise FormatError(f"{at}: a step has exactly line, note and vars")
        if not isinstance(step["line"], int) or not 1 <= step["line"] <= lines:
            raise FormatError(f"{at}: line {step['line']!r} isn't a line of the example (1 to {lines})")
        if not isinstance(step["note"], str) or not step["note"].strip():
            raise FormatError(f"{at}: the note is empty")
        if not isinstance(step["vars"], dict):
            raise FormatError(f"{at}: vars maps each variable's name to its state")
        for name, var in step["vars"].items():
            if (
                not isinstance(var, dict)
                or var.get("state") not in STEP_STATES
                or set(var) - {"state", "value", "to"}
            ):
                raise FormatError(
                    f"{at}: {name} needs a state ({', '.join(sorted(STEP_STATES))}), and may have value and to"
                )
            if "to" in var and var["state"] not in ("ref", "mut-ref"):
                raise FormatError(f"{at}: {name}: only a ref or mut-ref borrows something (to)")
            if "to" in var and var["to"] not in step["vars"]:
                raise FormatError(f"{at}: {name} borrows {var['to']!r}, which isn't in this step")
            if "value" in var and not isinstance(var["value"], str):
                raise FormatError(f"{at}: {name}: value is the text to show, a string")
    return steps


def read_exercise(folder: pathlib.Path):
    """(track row, lesson-page entry, grade entry or None, wrong answers) of one exercise folder."""
    meta = read_json(folder / "exercise.json")
    where = str(folder / "exercise.md")
    title, prompt, sections = md_sections(read(folder / "exercise.md"), where)
    row = {"id": meta["id"], "t": title, "p": md_verbatim(prompt)}
    lang, solution = code_file(folder, "solution")
    entry = {
        "lang": lang,
        "hints": md_items(sections.get("Hints", "")),
        "explain": md_text(sections.get("Explanation", "")),
        "solution": solution,
    }
    grade: dict | None = None
    if (folder / "tests.py").exists():
        starter = code_file(folder, "starter")
        grade = {"main": bool(meta.get("main")), "starter": starter[1] if starter else "", "cases": []}
        grade["cases"] = parse_tests(folder / "tests.py")
    elif (folder / "tests.rs").exists():  # the Rust course
        starter = code_file(folder, "starter")
        grade = {"rust": True, "starter": starter[1] if starter else ""}
        prelude, grade["cases"] = parse_tests_rs(folder / "tests.rs")
        if prelude is not None:
            grade["prelude"] = prelude
        if (folder / "mutation.json").exists():  # the learner writes the tests (see lessons/README.md)
            grade["mutation"] = read_json(folder / "mutation.json")
            grade["play"] = grade["mutation"]["impl"] + "\n"
        else:
            grade["tests"] = rust_grader().test_module(grade)
    if grade is not None and meta.get("partial"):
        grade["partial"] = True
    if grade is not None and (folder / "generated.json").exists():
        generated = read_json(folder / "generated.json")
        grade |= {k: generated[k] for k in GENERATED if k in generated}
    wrong_folder = folder / "wrong"
    wrong = [
        read(p)
        for p in sorted(wrong_folder.glob("*"), key=lambda p: (len(p.stem), p.stem))
        if p.suffix in LANGUAGES
    ]
    checklist = md_items(sections["Checklist"]) if "Checklist" in sections else None
    return row, entry, grade, wrong, checklist


def read_lesson(folder: pathlib.Path):
    """(track item, {content section: value}, {exercise section: {eid: value}}, {eid: wrong answers}) of
    one lesson folder. Exercise sections are "grade" (the hidden tests) and "chk" (project checklists)."""
    meta = read_json(folder / "lesson.json")
    lid = meta["id"]
    title, intro, sections = md_sections(read(folder / "lesson.md"), str(folder / "lesson.md"))
    deep: dict = {}
    for key, heading in LESSON_SECTIONS:
        if heading in sections:
            deep[key] = md_items(sections[heading])

    _, _, example_sections = md_sections(read(folder / "examples.md"), str(folder / "examples.md"))
    checks = read_json(folder / "checks.json") if (folder / "checks.json").exists() else {}
    page_example, deep_examples = None, []
    for heading, body in example_sections.items():
        match = re.fullmatch(r"(Worked example|Example (\d+)): (.*)", heading)
        if not match:
            raise FormatError(f"{folder}/examples.md: unexpected heading '## {heading}'")
        if match.group(2) is None:
            page_example = read_example(folder, "example", match.group(3), md_text(body), deep=False)
        else:
            stem = f"example-{match.group(2)}"
            example = read_example(folder, stem, match.group(3), md_text(body), deep=True)
            if stem in checks:
                example["check"] = checks[stem]
            deep_examples.append(example)
    if page_example is None:
        raise FormatError(f"{folder}/examples.md: needs a '## Worked example: <title>' section")
    deep_items = list(deep.items())
    deep = dict(deep_items[:2] + [("examples", deep_examples)] + deep_items[2:])
    if "Figures" in sections:
        alts = md_items(sections["Figures"])
        deep["figures"] = [
            {"alt": alt, "html": read(folder / f"figure-{n}.html")} for n, alt in enumerate(alts, start=1)
        ]

    exercises = in_order(find(folder / "exercises", "exercise.json"), meta["exercises"], str(folder))
    rows, entries, wrongs = [], {}, {}
    by_exercise: dict[str, dict] = {"grade": {}, "chk": {}}
    for exercise_folder in exercises:
        row, entry, grade, wrong, checklist = read_exercise(exercise_folder)
        rows.append(row)
        entries[row["id"]] = entry
        if grade is not None:
            by_exercise["grade"][row["id"]] = grade
        if checklist is not None:
            by_exercise["chk"][row["id"]] = checklist
        if wrong:
            wrongs[row["id"]] = wrong

    item = {"id": lid, "t": title, "min": meta["minutes"], "learn": md_text(intro), "kind": meta["kind"]}
    item["ex"] = rows
    content = {"lessons": {"example": page_example, "exercises": entries}, "deep": deep}
    if "example" in checks:
        content["checks"] = checks["example"]
    return item, content, by_exercise, wrongs


def read_chapter(folder: pathlib.Path) -> dict:
    """Everything one chapter folder holds, in the shapes page/data/ uses:
    {"entry": track entry, "content": {section: {key: value}}, "wrong": {eid: [code]}}."""
    meta = read_json(folder / "chapter.json")
    cid = meta["id"]
    entry = {"id": cid, "n": meta["n"]}
    entry |= {k: meta[k] for k in ("book",) if k in meta}  # Track 1 chapters belong to a book
    entry |= {"t": meta["title"]}
    entry |= {k: meta[k] for k in ("repo",) if k in meta}  # Track 3 chapters build a repository
    entry |= {"goal": meta["goal"], "res": meta["resources"], "items": []}
    content: dict[str, dict] = {section: {} for section in CONTENT_SECTIONS}
    wrong: dict[str, list[str]] = {}
    for lesson_folder in in_order(find(folder, "lesson.json"), meta["lessons"], str(folder)):
        item, lesson_content, by_exercise, wrongs = read_lesson(lesson_folder)
        entry["items"].append(item)
        for section, value in lesson_content.items():
            content[section][item["id"]] = value
        for section, values in by_exercise.items():
            content[section] |= values
        wrong |= wrongs
    if (folder / "quiz.json").exists():
        content["quiz"][cid] = read_json(folder / "quiz.json")
    if (folder / "recap.md").exists():
        content["recaps"][cid] = read_recap(folder / "recap.md")
    return {"entry": entry, "content": content, "wrong": wrong, "folder": folder}


# Recap sections besides Summary, Functions and Next: (key, heading, bulleted).
RECAP_EXTRAS = [
    ("explore", "Explore further", True),
    ("repo", "Repository", False),
    ("cv", "For your CV", True),
]


def table_cells(line: str) -> list[str]:
    """The cells of a Markdown table row; "\\|" is a "|" inside a cell."""
    cells = re.split(r"(?<!\\)\|", line.strip().removeprefix("|").removesuffix("|"))
    return [c.strip().replace("\\|", "|") for c in cells]


def read_recap(path: pathlib.Path) -> dict:
    _, _, sections = md_sections(read(path), str(path))
    functions = []
    for line in sections.get("Functions", "").split("\n"):
        cells = table_cells(line) if line.strip() else []
        if len(cells) == 2 and cells != ["Call", "What it does"] and not set(cells[0]) <= set("-: "):
            functions.append(cells)
    recap = {
        "summary": md_items(sections["Summary"]),
        "functions": functions,
        "next": md_text(sections["Next"]),
    }
    for key, heading, bulleted in RECAP_EXTRAS:
        if heading in sections:
            recap[key] = md_items(sections[heading]) if bulleted else md_text(sections[heading])
    return recap


def all_chapters() -> list[dict]:
    return [read_chapter(folder) for _, folder in chapter_folders()]


# ---------------------------------------------------------------- assembling and splitting page/data
def reference(folder: pathlib.Path) -> str:
    """How a track file names a chapter folder: its path from the repository root."""
    return folder.relative_to(ROOT).as_posix()


def assemble(name: str, raw, chapters: list[dict] | None = None):
    """page/data/<name>.json together with the lesson folders. A caller that needs several names passes
    all_chapters() along, so the folders are read only once."""
    if name in TRACKS:
        by_folder = {reference(ch["folder"]): ch for ch in chapters or all_chapters()}
        out = []
        for entry in raw:
            if isinstance(entry, str):
                if entry not in by_folder:
                    raise FormatError(f"page/data/{name}.json names {entry}, which has no chapter.json")
                out.append(by_folder.pop(entry)["entry"])
            else:
                out.append(entry)
        return out
    if name == "content":
        for chapter in chapters or all_chapters():
            for section, values in chapter["content"].items():
                for key, value in values.items():
                    if key in raw[section]:
                        raise FormatError(f"{section}[{key}] is in both content.json and {chapter['folder']}")
                    raw[section][key] = value
    return raw


def canonical(obj) -> str:
    return json.dumps(obj, ensure_ascii=False, sort_keys=True)


def split(name: str, full):
    """The inverse of assemble(): what page/data/<name>.json should hold. Generated data for an
    exercise in a lesson folder is written to its generated.json; any other change to a lesson
    folder's content is refused, because the folder is where it's edited."""
    chapters = all_chapters()
    if name in TRACKS:
        by_id = {ch["entry"]["id"]: ch for ch in chapters}
        out = []
        for entry in full:
            chapter = by_id.get(entry.get("id")) if isinstance(entry, dict) else None
            if chapter is None:
                out.append(entry)
                continue
            if canonical(entry) != canonical(chapter["entry"]):
                raise FormatError(
                    f"chapter {entry['id']} lives in {reference(chapter['folder'])}: edit it there"
                )
            out.append(reference(chapter["folder"]))
        return out
    if name != "content":
        return full
    for chapter in chapters:
        for section, values in chapter["content"].items():
            for key, folder_value in values.items():
                value = full[section].pop(key, None)
                if section == "grade":
                    value = dict(value or {})
                    generated = {k: value.pop(k) for k in GENERATED if k in value}
                    folder_value = {k: v for k, v in folder_value.items() if k not in GENERATED}
                    write_generated(chapter["folder"], key, generated)
                if canonical(value) != canonical(folder_value):
                    raise FormatError(
                        f"{section}[{key}] lives in {reference(chapter['folder'])}: edit it there, not in content.json"
                    )
    return full


def write_generated(chapter_folder: pathlib.Path, eid: str, generated: dict) -> None:
    for meta in chapter_folder.glob("*/exercises/*/exercise.json"):
        if read_json(meta)["id"] == eid:
            path = meta.parent / "generated.json"
            if generated:
                write_json(path, generated)
            elif path.exists():
                path.unlink()
            return
    raise FormatError(f"no exercise folder for {eid} in {chapter_folder}")


def wrong_answers() -> dict:
    """{exercise id: [wrong answers]} from the lesson folders (each must fail at least one test)."""
    out: dict[str, list[str]] = {}
    for chapter in all_chapters():
        out |= chapter["wrong"]
    return out


def exercise_folders() -> dict:
    """{exercise id: folder} for every exercise in lessons/."""
    return {
        read_json(meta)["id"]: meta.parent for meta in sorted(LESSONS.glob("*/*/*/exercises/*/exercise.json"))
    }


# ---------------------------------------------------------------- converting a chapter
def convert(chapter_id: str) -> None:
    """Move one chapter out of page/data/ into lessons/, then check that nothing changed."""
    from . import coursepage

    content_before = coursepage.load_data("content")
    track_name, chapter = None, None
    raw_tracks = {name: read_json(DATA / f"{name}.json") for name in TRACKS}
    for name, raw in raw_tracks.items():
        for entry in raw:
            if isinstance(entry, dict) and entry.get("id") == chapter_id:
                track_name, chapter = name, entry
    if chapter is None or track_name is None:
        raise SystemExit(f"no chapter {chapter_id} in page/data/track*.json (already converted?)")
    track_before = coursepage.load_data(track_name)
    folder = LESSONS / track_name / f"{chapter_id}-{slug(chapter['t'])}"
    if folder.exists():
        raise SystemExit(f"{folder} already exists")
    wrong, extra_meta = spec_wrong_answers()

    write_chapter(folder, chapter, content_before, wrong, extra_meta)

    raw_content = read_json(DATA / "content.json")
    for item in chapter["items"]:
        for section in ("lessons", "deep", "checks"):
            raw_content[section].pop(item["id"], None)
        for row in item["ex"]:
            for section in ("grade", "chk"):
                raw_content[section].pop(row["id"], None)
    for section in ("quiz", "recaps"):
        raw_content[section].pop(chapter_id, None)
    raw_track = [reference(folder) if e is chapter else e for e in raw_tracks[track_name]]
    write(DATA / "content.json", json.dumps(raw_content, ensure_ascii=False, indent=1) + "\n")
    write(DATA / f"{track_name}.json", json.dumps(raw_track, ensure_ascii=False, indent=1) + "\n")

    problems = differences(normalized(content_before), normalized(coursepage.load_data("content")), "content")
    problems += differences(track_before, coursepage.load_data(track_name), track_name)
    if problems:
        print("\n".join(problems[:40]))
        raise SystemExit("the converted chapter doesn't read back the same (see above)")
    moved = sorted(e for e in wrong if e in exercise_folders())
    print(f"converted {chapter_id} into {reference(folder)}; it reads back the same")
    if moved:
        print(
            f"wrong answers copied from tools/specs for {', '.join(moved)}: remove those exercises from the specs"
        )


def spec_wrong_answers():
    """({exercise id: wrong answers}, {exercise id: extra exercise.json fields}) from tools/specs."""
    import importlib

    out: dict[str, list[str]] = {}
    meta: dict[str, dict] = {}
    for path in sorted((ROOT / "tools" / "specs").glob("*.py")):
        if path.stem == "__init__" or path.stem.startswith(("rs", "_")):
            continue
        module = importlib.import_module(f"tools.specs.{path.stem}")
        for eid, bads in getattr(module, "BAD", {}).items():
            out.setdefault(eid, []).extend(b for b in bads if isinstance(b, str))
    return out, meta


def write_chapter(folder: pathlib.Path, chapter: dict, content: dict, wrong: dict, extra_meta=None) -> None:
    cid = chapter["id"]
    known = {"id", "n", "book", "t", "repo", "goal", "res", "items"}
    if set(chapter) - known:
        raise SystemExit(f"chapter {cid} has fields the format doesn't cover yet: {set(chapter) - known}")
    meta = {"id": cid, "n": chapter["n"]}
    meta |= {k: chapter[k] for k in ("book",) if k in chapter}
    meta |= {"title": chapter["t"]}
    meta |= {k: chapter[k] for k in ("repo",) if k in chapter}
    meta |= {"goal": chapter["goal"], "resources": chapter["res"]}
    meta |= {"lessons": [item["id"] for item in chapter["items"]]}
    write_json(folder / "chapter.json", meta)
    if cid in content["quiz"]:
        write_json(folder / "quiz.json", content["quiz"][cid])
    if cid in content["recaps"]:
        recap = content["recaps"][cid]
        where = f"recap {cid}"
        known = {"summary", "functions", "next"} | {key for key, _, _ in RECAP_EXTRAS}
        if set(recap) - known:
            raise SystemExit(f"{where} has fields the format doesn't cover yet: {set(recap) - known}")
        rows = ["| Call | What it does |", "| --- | --- |"]
        for call, what in recap["functions"]:
            if "\\|" in call + what or "\n" in call + what:
                raise SystemExit(f"{where}: a functions-table cell has a newline or '\\|'")
            rows.append("| " + " | ".join(cell.replace("|", "\\|") for cell in (call, what)) + " |")
        text = [
            f"# Recap: {chapter['t']}",
            "",
            "## Summary",
            "",
            md_write_items(recap["summary"], True, where),
        ]
        text += ["", "## Functions", "", *rows, "", "## Next", "", one_line(recap["next"], where)]
        for key, heading, bulleted in RECAP_EXTRAS:
            if key in recap:
                body = md_write_items(recap[key], True, where) if bulleted else one_line(recap[key], where)
                text += ["", f"## {heading}", "", body]
        write(folder / "recap.md", "\n".join(text) + "\n")
    for item in chapter["items"]:
        write_lesson(folder / f"{item['id']}-{slug(item['t'])}", item, content, wrong, extra_meta or {})


def write_lesson(folder: pathlib.Path, item: dict, content: dict, wrong: dict, extra_meta: dict) -> None:
    lid = item["id"]
    where = f"lesson {lid}"
    if set(item) - {"id", "t", "min", "learn", "kind", "ex"}:
        raise SystemExit(f"{where} has fields the format doesn't cover yet: {set(item)}")
    write_json(
        folder / "lesson.json",
        {"id": lid, "minutes": item["min"], "kind": item["kind"], "exercises": [r["id"] for r in item["ex"]]},
    )
    deep = content["deep"].get(lid) or {}
    if set(deep) - {"idea", "how", "examples", "mistakes", "keys", "figures"}:
        raise SystemExit(f"{where}: lesson text has sections the format doesn't cover yet: {set(deep)}")
    text = [f"# {item['t']}", "", one_line(item["learn"], where)]
    for key, heading in LESSON_SECTIONS:
        if key in deep:
            text += ["", f"## {heading}", "", md_write_items(deep[key], key in BULLETED, where)]
    if "figures" in deep:
        text += ["", "## Figures", "", md_write_items([f["alt"] for f in deep["figures"]], False, where)]
        for n, figure in enumerate(deep["figures"], start=1):
            write(folder / f"figure-{n}.html", figure["html"])
    write(folder / "lesson.md", "\n".join(text) + "\n")

    lesson = content["lessons"][lid]
    if set(lesson) - {"example", "exercises"}:
        raise SystemExit(f"{where} has fields the format doesn't cover yet: {set(lesson)}")
    examples = [("example", "Worked example", lesson["example"])]
    examples += [(f"example-{n}", f"Example {n}", e) for n, e in enumerate(deep.get("examples", []), start=1)]
    checks = {"example": content["checks"][lid]} if lid in content["checks"] else {}
    md = [f"# Examples for {lid}"]
    labels, steps = {}, {}
    for stem, label, example in examples:
        if set(example) - {
            "title",
            "lang",
            "code",
            "note",
            "output",
            "sample",
            "stdin",
            "check",
            "label",
            "steps",
        }:
            raise SystemExit(f"{where}: an example has fields the format doesn't cover yet: {set(example)}")
        if example.get("sample") not in (None, True) or (example.get("sample") and "output" not in example):
            raise SystemExit(f"{where}: an example's 'sample' should be true, beside an output")
        # No language means Python (see normalized()).
        write(folder / f"{stem}{EXTENSIONS[example.get('lang', 'python')]}", example["code"])
        if "output" in example:
            write(folder / f"{stem}{'.sample' if example.get('sample') else ''}.out", example["output"])
        if "stdin" in example:
            write(folder / f"{stem}.in", example["stdin"])
        if "check" in example:
            checks[stem] = example["check"]
        if "label" in example:
            labels[stem] = example["label"]
        if "steps" in example:
            steps[stem] = example["steps"]
        md += ["", f"## {label}: {one_line(example['title'], where)}", "", one_line(example["note"], where)]
    write(folder / "examples.md", "\n".join(md) + "\n")
    if checks:
        write_json(folder / "checks.json", checks)
    if labels:
        write_json(folder / "labels.json", labels)
    if steps:
        write_json(folder / "steps.json", steps)

    for row in item["ex"]:
        write_exercise(
            folder / "exercises" / f"{row['id']}-{slug(row['t'])}", row, content, wrong, extra_meta
        )


def write_exercise(folder: pathlib.Path, row: dict, content: dict, wrong: dict, extra_meta: dict) -> None:
    eid = row["id"]
    where = f"exercise {eid}"
    entry = next(
        lesson["exercises"][eid] for lesson in content["lessons"].values() if eid in lesson["exercises"]
    )
    if set(entry) - {"lang", "hints", "explain", "solution"} or set(row) - {"id", "t", "p"}:
        raise SystemExit(f"{where} has fields the format doesn't cover yet: {set(entry) | set(row)}")
    grade = content["grade"].get(eid)
    meta = {"id": eid}
    if grade is not None and grade.get("rust"):
        check_rust_grade(grade, where)
        meta |= extra_meta.get(eid, {})
    elif grade is not None:
        if set(grade) - {"main", "starter", "partial", "cases", *GENERATED}:
            raise SystemExit(
                f"{where}: its grader spec has fields the format doesn't cover yet: {set(grade)}"
            )
        meta["main"] = grade["main"]
    if grade is not None and "partial" in grade:
        if grade["partial"] is not True:
            raise SystemExit(f"{where}: its grader spec's 'partial' should be true")
        meta["partial"] = True
    write_json(folder / "exercise.json", meta)
    text = f"# {one_line(row['t'], where)}\n\n{md_write_verbatim(row['p'], where)}\n\n## Hints\n\n"
    text += f"{md_write_items(entry['hints'], True, where)}\n\n## Explanation\n\n{one_line(entry['explain'], where)}\n"
    if eid in content["chk"]:
        text += f"\n## Checklist\n\n{md_write_items(content['chk'][eid], True, where)}\n"
    write(folder / "exercise.md", text)
    ext = EXTENSIONS[entry["lang"]]
    write(folder / f"solution{ext}", entry["solution"])
    if grade is not None:
        write(folder / f"starter{ext}", grade["starter"])
        if grade.get("rust"):
            write_tests_rs(folder / "tests.rs", eid, row["t"], grade)
            if "mutation" in grade:
                write_json(folder / "mutation.json", grade["mutation"])
        else:
            write_tests(folder / "tests.py", eid, row["t"], grade["cases"])
        generated = {k: grade[k] for k in GENERATED if k in grade}
        if generated:
            write_json(folder / "generated.json", generated)
    for n, bad in enumerate(wrong.get(eid, []), start=1):
        write(folder / "wrong" / f"{n}{ext}", bad)


def check_rust_grade(grade: dict, where: str) -> None:
    """Refuse a Rust grader spec whose derived fields wouldn't come back from tests.rs as they are."""
    known = {"rust", "starter", "partial", "cases", "prelude", "tests", "mutation", "play", *GENERATED}
    if set(grade) - known or grade["rust"] is not True:
        raise SystemExit(f"{where}: its grader spec has fields the format doesn't cover yet: {set(grade)}")
    if "mutation" in grade:
        if "tests" in grade or grade.get("play") != grade["mutation"]["impl"] + "\n":
            raise SystemExit(f"{where}: a write-the-tests spec should have play = impl + newline, no tests")
    elif grade.get("tests") != rust_grader().test_module(grade):
        raise SystemExit(f"{where}: its tests aren't what rsgrade.test_module makes from its cases")


# ---------------------------------------------------------------- comparing
def normalized(content: dict) -> dict:
    """content with the differences the lesson format can't keep, and that change nothing, smoothed out:
    - every test check starts with a line of code and ends in exactly one newline (checks are written
      as function bodies; the grader runs them the same and never shows their line numbers);
    - every worked example names its language. Some of the Python course's leave it out, and the page
      and tools.dep_audit then take it as Python; in lessons/ it comes from the file's extension."""
    content = json.loads(json.dumps(content))
    for grade in content.get("grade", {}).values():
        for entry in (grade or {}).get("cases", []):
            if isinstance(entry.get("check"), str):
                entry["check"] = entry["check"].strip("\n") + "\n"
    for lesson in content.get("lessons", {}).values():
        if isinstance(lesson, dict) and isinstance(lesson.get("example"), dict):
            lesson["example"].setdefault("lang", "python")
    return content


def differences(old, new, path: str) -> list[str]:
    """Where two JSON values differ, ignoring the order of keys inside objects."""
    if isinstance(old, dict) and isinstance(new, dict):
        out = [f"{path}.{k}: only in the first" for k in old if k not in new]
        out += [f"{path}.{k}: only in the second" for k in new if k not in old]
        for k in old:
            if k in new:
                out += differences(old[k], new[k], f"{path}.{k}")
        return out
    if isinstance(old, list) and isinstance(new, list):
        if len(old) != len(new):
            return [f"{path}: {len(old)} items, then {len(new)}"]
        return [
            d
            for i, (a, b) in enumerate(zip(old, new, strict=True))
            for d in differences(a, b, f"{path}[{i}]")
        ]
    return [] if old == new else [f"{path}: {str(old)[:80]!r} became {str(new)[:80]!r}"]


BLOCK = re.compile(r'(<script type="application/json" id="([^"]+)">)(.*?)(</script>)', re.S)


def compare_pages(old_html: str, new_html: str) -> list[str]:
    """Differences between two built pages: the HTML outside the JSON blocks must be byte for byte the
    same, and each JSON block must hold the same data (see normalized() and differences())."""
    old_blocks = {m.group(2): m.group(3) for m in BLOCK.finditer(old_html)}
    new_blocks = {m.group(2): m.group(3) for m in BLOCK.finditer(new_html)}
    problems = []
    if BLOCK.sub(r"\1\4", old_html) != BLOCK.sub(r"\1\4", new_html):
        problems.append("the HTML outside the JSON blocks differs")
    if sorted(old_blocks) != sorted(new_blocks):
        problems.append(f"different JSON blocks: {sorted(old_blocks)} / {sorted(new_blocks)}")
    for block in old_blocks.keys() & new_blocks.keys():
        old, new = json.loads(old_blocks[block]), json.loads(new_blocks[block])
        if block == "pycc-content":
            old, new = normalized(old), normalized(new)
        problems += differences(old, new, block)
    return problems


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The lesson folders in lessons/ (see lessons/README.md).")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("convert", help="move a chapter from page/data/ into lessons/").add_argument(
        "chapter"
    )
    compare = commands.add_parser("compare", help="check that two built pages hold the same course")
    compare.add_argument("old")
    compare.add_argument("new")
    args = parser.parse_args(argv)
    try:
        if args.command == "convert":
            convert(args.chapter)
            return 0
        problems = compare_pages(read(pathlib.Path(args.old)), read(pathlib.Path(args.new)))
    except FormatError as e:
        print(f"lesson format: {e}")
        return 1
    for problem in problems[:60]:
        print(problem)
    print("the same course" if not problems else f"{len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
