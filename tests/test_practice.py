"""The "Find the bug" and "Write the tests" data (tools/content/practice.py)."""

import unittest
from unittest import mock

from tools import lessons
from tools.content import practice


class PartialExerciseTest(unittest.TestCase):
    def test_rust_practice_data_leaves_out_partial_exercises(self):
        def spec(**extra):
            return {"rust": True, "starter": "", "cases": [{"name": "A case", "body": "f();"}], **extra}

        answer = "fn f() -> u8 {\n    1\n}\n"
        content = {
            "lessons": {"9.9": {"exercises": {"9.9a": {"solution": answer}, "9.9b": {"solution": answer}}}},
            "grade": {"9.9a": spec(), "9.9b": spec(partial=True)},
        }
        wrong = {eid: [answer.replace("1", "2")] for eid in ("9.9a", "9.9b")}
        with mock.patch.object(lessons, "wrong_answers", lambda: wrong), mock.patch("builtins.print"):
            practice.write_bugs(content, "rs")
            practice.write_mutants(content, "rs")
        self.assertIn("bug", content["grade"]["9.9a"])
        self.assertIn("mutants", content["grade"]["9.9a"])
        self.assertNotIn("bug", content["grade"]["9.9b"])
        self.assertNotIn("mutants", content["grade"]["9.9b"])


if __name__ == "__main__":
    unittest.main()
