"""The lesson format (tools/lessons.py): what it writes, it reads back unchanged."""

import ast
import json
import pathlib
import tempfile
import unittest
from unittest import mock

from tools import coursepage, lessons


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

    def test_case_needs_a_name(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "tests.py"
            path.write_text("def test_x():\n    assert True\n", encoding="utf-8")
            with self.assertRaises(lessons.FormatError):
                lessons.parse_tests(path)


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

    def test_page_data_names_existing_chapter_folders(self):
        for name in lessons.TRACKS:
            coursepage.load_data(name)  # raises FormatError for a missing folder


if __name__ == "__main__":
    unittest.main()
