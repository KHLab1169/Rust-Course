"""The lesson format (tools/lessons.py): what it writes, it reads back unchanged."""

import ast
import json
import pathlib
import re
import tempfile
import unittest
from unittest import mock

from tools import coursepage, lessons


class ModuleListsTest(unittest.TestCase):
    """The page lists every module's difficulty and course by hand. A module missing from either still
    shows, but as "Beginner" and counting toward no course."""

    def listed(self, file: str, start: str, end: str) -> str:
        text = (coursepage.ROOT / "page" / "js" / "app" / file).read_text(encoding="utf-8")
        return text[text.index(start) :].split(end, 1)[0]

    def test_every_module_has_a_level_and_one_course(self):
        modules = [m["id"] for n in (1, 2, 3) for m in coursepage.load_data(f"track{n}")]
        levels = re.findall(r"^  (\w+): [1-5],$", self.listed("core.js", "var LV_MOD = {", "\n};"), re.M)
        courses = re.findall(
            r'"([a-z]\d+[a-z]?)"', self.listed("quizzes-and-exams.js", "var COURSES = [", "\n];")
        )
        self.assertEqual(sorted(levels), sorted(modules))
        self.assertEqual(sorted(courses), sorted(modules))


class MarkdownTest(unittest.TestCase):
    def test_items_round_trip(self):
        for bulleted in (True, False):
            items = ["First **item**.", "Second item with `code`."]
            text = lessons.md_write_items(items, bulleted, "test")
            self.assertEqual(lessons.md_items(text), items)

    def test_wrapped_lines_join(self):
        self.assertEqual(lessons.md_items("One long\nparagraph.\n\nTwo."), ["One long paragraph.", "Two."])
        self.assertEqual(lessons.md_items("- a\n  continued\n- b"), ["a continued", "b"])

    def test_refuses_what_would_read_back_differently(self):
        for items, bulleted in (
            (["two\nlines"], True),
            (["- looks like a list"], False),
            ([" padded"], True),
        ):
            with self.assertRaises(lessons.FormatError):
                lessons.md_write_items(items, bulleted, "test")

    def test_prompt_kept_verbatim(self):
        prompt = "Read a number.\n\nExamples:\n- input 1 → output 2\n- input 2 → output 4"
        page = f"# Title\n\n{lessons.md_write_verbatim(prompt, 'test')}\n\n## Hints\n\n- a\n"
        title, intro, sections = lessons.md_sections(page, "test")
        self.assertEqual((title, lessons.md_verbatim(intro)), ("Title", prompt))
        with self.assertRaises(lessons.FormatError):
            lessons.md_write_verbatim("## not a heading", "test")


class TestsFileTest(unittest.TestCase):
    def test_cases_round_trip(self):
        cases = [
            {"name": "Reads input", "stdin": "3\n", "check": "assert out == '6\\n', 'should print 6'\n"},
            {
                "name": "Reads input",
                "static": True,
                "check": "if True:\n    assert 'x' in code\n\nassert ns\n",
            },
        ]
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "tests.py"
            lessons.write_tests(path, "9.9a", "Example", cases)
            self.assertEqual(lessons.parse_tests(path), cases)
            ast.parse(path.read_text(encoding="utf-8"))  # it's real Python

    def test_rust_cases_round_trip(self):
        grade = {
            "rust": True,
            "prelude": "fn helper() -> u8 {\n    1\n}",
            "cases": [
                {"name": "Adds", "body": "assert_eq!(add(1, 2), 3);"},
                {
                    "name": "Panics on zero",
                    "body": "if true {\n    divide(1, 0);\n}",
                    "attrs": "#[should_panic]",
                },
                {"name": "Left for the learner", "body": ""},
                {"name": "Cleaned up", "forbid": [["\\.push\\(", "a push loop"]]},
            ],
        }
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "tests.rs"
            lessons.write_tests_rs(path, "9.9a", "Example", grade)
            self.assertEqual(lessons.parse_tests_rs(path), (grade["prelude"], grade["cases"]))

    def test_rust_exercise_keeps_partial(self):
        content = {
            "lessons": {
                "9.9": {
                    "exercises": {"9.9a": {"lang": "rust", "hints": ["h"], "explain": "e", "solution": "s"}}
                }
            },
            "grade": {
                "9.9a": {
                    "rust": True,
                    "starter": "fn f() {}",
                    "partial": True,
                    "cases": [{"name": "A case", "body": "    f();\n"}],
                    "tests": "the test module",
                }
            },
            "chk": {"9.9a": ["Finish it"]},
        }
        row = {"id": "9.9a", "t": "Example", "p": "Do it."}
        # Only the Rust course has rsgrade.py, and this file is the same in both.
        grader = mock.Mock(test_module=lambda grade: "the test module")
        with tempfile.TemporaryDirectory() as temp, mock.patch.object(lessons, "rust_grader", lambda: grader):
            folder = pathlib.Path(temp) / "9.9a-example"
            lessons.write_exercise(folder, row, content, {}, {})
            self.assertIs(lessons.read_json(folder / "exercise.json")["partial"], True)
            self.assertIs(lessons.read_exercise(folder)[2]["partial"], True)

    def test_case_needs_a_name(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "tests.py"
            path.write_text("def test_x():\n    assert True\n", encoding="utf-8")
            with self.assertRaises(lessons.FormatError):
                lessons.parse_tests(path)


class StepsTest(unittest.TestCase):
    CODE = "fn main() {\n    let s = String::new();\n    let r = &s;\n}"

    def test_a_good_timeline_reads_back(self):
        steps = [
            {"line": 2, "note": "s owns it", "vars": {"s": {"state": "owner", "value": '""'}}},
            {
                "line": 3,
                "note": "r borrows s",
                "vars": {"s": {"state": "owner"}, "r": {"state": "ref", "to": "s"}},
            },
        ]
        self.assertEqual(lessons.checked_steps(steps, self.CODE, "test"), steps)

    def test_refuses_what_the_page_could_not_show(self):
        owner = {"s": {"state": "owner"}}
        for steps in (
            [{"line": 2, "note": "only one", "vars": owner}],
            [{"line": 2, "note": "a", "vars": owner}, {"line": 9, "note": "past the end", "vars": owner}],
            [{"line": 2, "note": "a", "vars": owner}, {"line": 3, "note": " ", "vars": owner}],
            [
                {"line": 2, "note": "a", "vars": owner},
                {"line": 3, "note": "b", "vars": {"s": {"state": "lent"}}},
            ],
            [
                {"line": 2, "note": "a", "vars": owner},
                {"line": 3, "note": "b", "vars": {"r": {"state": "ref", "to": "x"}}},
            ],
            [
                {"line": 2, "note": "a", "vars": owner},
                {"line": 3, "note": "b", "vars": {"s": {"state": "owner", "to": "s"}}},
            ],
            [{"line": 2, "note": "a", "vars": owner}, {"line": 3, "note": "b", "vars": owner, "extra": 1}],
        ):
            with self.subTest(steps=steps), self.assertRaises(lessons.FormatError):
                lessons.checked_steps(steps, self.CODE, "test")


class ChapterRoundTripTest(unittest.TestCase):
    def test_every_field_reads_back(self):
        """A chapter using each optional field: written to a folder, it reads back the same."""
        chapter = {
            "id": "z1",
            "n": "Z1",
            "t": "Odd corners",
            "repo": "corner-shop",  # Track 3 chapters have a repository, and Track 2 ones no book
            "goal": "Cover every field.",
            "res": [],
            "items": [
                {
                    "id": "Z1.1",
                    "t": "Corners",
                    "min": 20,
                    "learn": "What this is about.",
                    "kind": "lesson",
                    "ex": [{"id": "Z1.1a", "t": "Count", "p": "Print 1."}],
                }
            ],
        }
        output = 'name,total\r\n"Tea, green",7.5\r\n'  # what csv.writer prints
        content = {
            "lessons": {
                "Z1.1": {
                    # no "lang": the page takes it as Python
                    "example": {"title": "One", "code": "print(1)\n", "output": "1\n", "note": "A note."},
                    "exercises": {
                        "Z1.1a": {
                            "lang": "python",
                            "hints": ["Use print."],
                            "explain": "Prints.",
                            "solution": "print(1)\n",
                        }
                    },
                }
            },
            "deep": {
                "Z1.1": {
                    "idea": ["An idea."],
                    "how": ["A step."],
                    "examples": [
                        {"lang": "python", "title": "CSV", "code": "...\n", "note": "N.", "output": output},
                        {
                            "lang": "xml",
                            "title": "Timing",
                            "code": "<a/>\n",
                            "note": "N.",
                            "output": "0.2 s\n",
                            "sample": True,
                        },
                    ],
                    "mistakes": ["A mistake."],
                    "keys": ["A key point."],
                }
            },
            "checks": {},
            "grade": {
                "Z1.1a": {
                    "main": True,
                    "starter": "",
                    "partial": True,
                    "cases": [{"name": "Prints", "check": "assert out\n"}],
                }
            },
            "chk": {"Z1.1a": ["It prints 1", "It has a test"]},
            "quiz": {},
            "recaps": {
                "z1": {
                    "summary": ["Done."],
                    "functions": [["a | b", "Either a or b"]],
                    "next": "Onwards.",
                    "explore": ["Try more."],
                    "repo": "corner-shop",
                    "cv": ["Built corner-shop."],
                }
            },
        }
        with tempfile.TemporaryDirectory() as tmp:
            folder = pathlib.Path(tmp) / "z1-odd-corners"
            lessons.write_chapter(folder, chapter, content, {"Z1.1a": ["print(2)\n"]})
            back = lessons.read_chapter(folder)
        self.assertEqual(back["entry"], chapter)
        self.assertEqual(back["wrong"], {"Z1.1a": ["print(2)\n"]})
        want = lessons.normalized(content)
        got = lessons.normalized(back["content"])
        for section in lessons.CONTENT_SECTIONS:
            self.assertEqual(lessons.differences(want[section], got[section], section), [], section)


class CourseDataTest(unittest.TestCase):
    def test_converted_chapters_split_back_to_what_is_committed(self):
        """Loading then saving the course data changes nothing, so the tools can't drift."""
        written = {}
        with mock.patch.object(
            lessons, "write_generated", lambda _, eid, data: written.__setitem__(eid, data)
        ):
            for name in ("content", *lessons.TRACKS):
                raw = json.loads((lessons.DATA / f"{name}.json").read_text(encoding="utf-8"))
                self.assertEqual(lessons.split(name, coursepage.load_data(name)), raw, name)
        for eid, data in written.items():  # generated data goes back to the folder it came from
            path = lessons.exercise_folders()[eid] / "generated.json"
            self.assertEqual(data, json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}, eid)

    def test_the_build_reads_the_lesson_folders_once(self):
        with mock.patch.object(lessons, "all_chapters", wraps=lessons.all_chapters) as reading:
            course = coursepage.load_course()
        self.assertEqual(reading.call_count, 1)
        for name, loaded in course.items():
            self.assertEqual(loaded, coursepage.load_data(name), name)

    def test_page_data_names_existing_chapter_folders(self):
        for name in lessons.TRACKS:
            coursepage.load_data(name)  # raises FormatError for a missing folder


if __name__ == "__main__":
    unittest.main()
