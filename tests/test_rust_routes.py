"""Tests for the Rust course's own endpoints in start.py (compile, grade, style, run).

uv run python -m unittest discover -s tests
"""

import os
import sys
import tempfile
import threading
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from test_courseapp import ServerTest  # noqa: E402

import courseapp  # noqa: E402
import rsgrade  # noqa: E402
import start  # noqa: E402

HELLO = 'fn main() {\n    println!("hello");\n}\n'


class RustRoutesTest(ServerTest):
    """Also reruns every shared endpoint test, through the Rust handler."""

    def setUp(self):
        self.folder = tempfile.mkdtemp()
        self.server = courseapp.CourseServer(self.folder, 0, start.RustCourseHandler)
        self.server.ta = courseapp.LocalTA({"OLLAMA_HOST": "http://127.0.0.1:9"})
        self.server.voicepack = courseapp.VoicePack(os.path.join(self.folder, "voice"), [])
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = self.server.url.rstrip("/")

    def test_rust_status(self):
        status, _, reply = self.request("GET", "/api/rust")
        self.assertEqual(status, 200)
        self.assertIn("rust", reply)

    def test_other_websites_cannot_compile(self):
        for path in ("/api/run", "/api/grade", "/api/style"):
            status = self.request("POST", path, {"code": HELLO}, origin="https://evil.example")[0]
            self.assertEqual(status, 403, path)

    def test_bad_requests(self):
        self.assertEqual(self.request("POST", "/api/run", [1])[0], 400)
        self.assertEqual(self.request("POST", "/api/run", {"code": 5})[0], 400)
        self.assertEqual(self.request("POST", "/api/run", {"code": HELLO, "stdin": 5})[0], 400)
        self.assertEqual(self.request("POST", "/api/grade", {"code": HELLO})[0], 400)  # no spec
        self.assertEqual(self.request("POST", "/api/style", {"code": HELLO, "spec": {"cases": 1}})[0], 400)

    @unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
    def test_run(self):
        # The first compile on a fresh machine can take a while; rsgrade itself allows 120 seconds.
        status, _, reply = self.request("POST", "/api/run", {"code": HELLO}, timeout=150)
        self.assertEqual(status, 200)
        self.assertIn("hello", str(reply))

    @unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
    def test_run_passes_the_input_on(self):
        request = {"code": ECHO, "stdin": "Ada\nGrace\n"}
        reply = self.request("POST", "/api/run", request, timeout=150)[2]
        self.assertEqual((reply["stdout"], reply["code"]), ("Hi Ada\nHi Grace\n", 0))


ECHO = """use std::io::{self, BufRead};

fn main() {
    for name in io::stdin().lock().lines() {
        println!("Hi {}", name.unwrap());
    }
}
"""
FLOOD = 'fn main() {\n    let line = "x".repeat(1023);\n    loop {\n        println!("{line}");\n    }\n}\n'


@unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
class OutputLimitTest(unittest.TestCase):
    """A program printing in an endless loop is stopped at MAX_OUTPUT_BYTES, long before RUN_SECONDS."""

    def test_run_stops_a_flood(self):
        started = time.monotonic()
        reply = rsgrade.run(FLOOD)
        self.assertLess(time.monotonic() - started, rsgrade.RUN_SECONDS + 60)  # compile time included
        self.assertEqual((reply["stderr"], reply["code"]), (rsgrade.TOO_MUCH, -1))
        self.assertEqual(len(reply["stdout"]), 20000)

    def test_grade_reports_a_flood(self):
        # Inside a test the harness keeps println! output itself, so this ends at RUN_SECONDS rather
        # than at the output limit; either way the test fails and nothing large reaches the server.
        code = 'pub fn add(a: i32, b: i32) -> i32 {\n    loop {\n        println!("{}", "x".repeat(1023));\n    }\n}\n'
        spec = {"cases": [{"name": "Adds", "body": "assert_eq!(add(2, 3), 5);"}]}
        [test] = rsgrade.grade(code, spec)["tests"]
        self.assertFalse(test["ok"])
        self.assertTrue(test["msg"].startswith("Did not finish"), test["msg"])

    def test_normal_output_is_untouched(self):
        reply = rsgrade.run(HELLO)
        self.assertEqual((reply["stdout"], reply["stderr"], reply["code"]), ("hello\n", "", 0))


@unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
class RunTest(unittest.TestCase):
    """What Run does with programs that need something, or that aren't whole programs."""

    def test_no_input_is_the_end_of_the_input(self):
        self.assertEqual(rsgrade.run(ECHO)["code"], 0)  # it doesn't wait for someone to type

    def test_a_lot_of_unread_input(self):
        self.assertEqual(rsgrade.run(HELLO, stdin="x" * 1_000_000)["stdout"], "hello\n")

    def test_no_main(self):
        for code in (
            "fn one() -> i32 {\n    1\n}\n",
            "// fn main() {}\nfn one() {}\n",
            "/*\nfn main() {}\n*/\n",
            "",
        ):
            self.assertEqual(rsgrade.run(code), {"error": rsgrade.NO_MAIN})

    def test_your_own_tests_run_without_a_main(self):
        reply = rsgrade.run("#[test]\nfn adds() {\n    assert_eq!(1 + 1, 3);\n}\n")
        self.assertIn("test adds ... FAILED", reply["stdout"])
        self.assertGreater(reply["code"], 0)

    def test_a_panic_points_at_your_code(self):
        reply = rsgrade.run('fn main() {\n    panic!("oh no");\n}\n')
        self.assertIn("panicked at your code:2:5", reply["stderr"])

    def test_a_compiler_error_has_its_line(self):
        self.assertEqual(rsgrade.run('fn main() {\n    let n: i32 = "no";\n}\n')["errline"], 2)

    def test_an_outside_crate_is_explained(self):
        for code in ("use rand::Rng;\nfn main() {}\n", "fn main() {\n    rand::random::<u8>();\n}\n"):
            error = rsgrade.run(code)["error"]
            self.assertIn("an outside crate (rand)", error)
            self.assertIn("your code:", error)  # and what the compiler said


@unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
class ErrorLocationTest(unittest.TestCase):
    """Compiler errors say where the line really is: the learner's code or the course's hidden tests."""

    SPEC = {"cases": [{"name": "Adds", "body": 'assert_eq!(add(2, 3), 5, "add(2, 3)");'}]}

    def locations(self, error):
        return [line.strip() for line in error.splitlines() if line.strip().startswith(("-->", ":::"))]

    def test_error_in_the_tests_is_not_called_your_code(self):
        # The learner's add takes one argument; the hidden test calls it with two.
        error = rsgrade.grade("pub fn add(a: i32) -> i32 { a }", self.SPEC)["error"]
        self.assertIn("--> the course's tests", self.locations(error))
        self.assertIn("--> your code:1:8", self.locations(error))  # the note points at their function
        self.assertNotIn("exercise.rs", error)

    def test_error_in_the_learner_code(self):
        reply = rsgrade.grade("\npub fn add(a: i32, b: i32) -> i32 {\n    a + c\n}", self.SPEC)
        self.assertEqual(self.locations(reply["error"]), ["--> your code:3:9"])
        self.assertEqual(reply["errline"], 3)

    def test_run_errors_are_all_your_code(self):
        error = rsgrade.run('fn main() {\n    let number: i32 = "no";\n}')["error"]
        self.assertEqual(self.locations(error), ["--> your code:2:23"])


@unittest.skipUnless(rsgrade.status().get("rust"), "Rust isn't installed")
class HonestResultsTest(unittest.TestCase):
    """Results come from the tests themselves, not from text the learner's code can print (#51)."""

    SPEC = {"cases": [{"name": "Adds", "body": "assert_eq!(add(2, 3), 5);"}]}

    def test_printed_result_lines_do_not_pass(self):
        fake = "test grader_tests::t01_adds ... ok"
        code = (
            "pub fn add(a: i32, b: i32) -> i32 {\n"
            "    use std::io::Write;\n"
            f'    let _ = writeln!(std::io::stdout(), "\\n{fake}\\n");\n'
            "    a - b\n"
            "}\n"
        )
        [test] = rsgrade.grade(code, self.SPEC)["tests"]
        self.assertFalse(test["ok"])
        exits = code.replace("    a - b\n", "    std::process::exit(0);\n")
        [test] = rsgrade.grade(exits, self.SPEC)["tests"]
        self.assertFalse(test["ok"])

    def test_right_answers_and_expected_panics_still_pass(self):
        spec = {
            "cases": [
                {"name": "Adds", "body": "assert_eq!(add(2, 3), 5);"},
                {"name": "Panics", "attrs": '#[should_panic(expected = "too big")]', "body": "add(100, 1);"},
                {"name": "Returns early", "body": "if add(1, 1) == 2 {\n    return;\n}\npanic!();"},
            ]
        }
        code = 'pub fn add(a: i32, b: i32) -> i32 {\n    assert!(a < 100, "too big");\n    a + b\n}\n'
        self.assertEqual([t["ok"] for t in rsgrade.grade(code, spec)["tests"]], [True, True, True])
        wrong_panic = code.replace('"too big"', '"other"')
        self.assertEqual([t["ok"] for t in rsgrade.grade(wrong_panic, spec)["tests"]], [True, False, True])


class ForbidTest(unittest.TestCase):
    """The clean-up checks read the code, ignoring comments and what is inside strings (#51)."""

    SPEC = {"cases": [{"name": "No push", "forbid": [["\\.push\\(", "a push loop"]]}]}

    def ok(self, code):
        return rsgrade.static_checks(code, self.SPEC)[0]["ok"]

    def test_comments_and_strings(self):
        self.assertTrue(self.ok("let v: Vec<i32> = (0..3).collect(); // no v.push(1) here"))
        self.assertTrue(self.ok("/* v.push(1) /* nested */ v.push(2) */ let n = 1;"))
        self.assertTrue(self.ok('let hint = "v.push(1) is slow";'))
        self.assertTrue(self.ok('let raw = r#"v.push("x")"#;'))
        self.assertFalse(
            self.ok('let url = "http://example.com"; v.push(1);'), "// in a string is not a comment"
        )
        self.assertFalse(self.ok("let quote = '\"'; v.push(1);"), "a quote character does not start a string")
        self.assertFalse(
            self.ok("fn first<'a>(v: &'a mut Vec<i32>) { v.push(1); }"), "lifetimes are not chars"
        )
        self.assertFalse(
            self.ok('let s = "say \\"hi\\""; v.push(1);'), "escaped quotes stay inside the string"
        )

    def test_patterns_that_include_quotes_still_work(self):
        spec = {"cases": [{"name": "New", "forbid": [['String::from\\(""\\)', 'String::from("")']]}]}
        self.assertFalse(rsgrade.static_checks('let s = String::from("");', spec)[0]["ok"])
        self.assertTrue(rsgrade.static_checks('let s = String::from("x");', spec)[0]["ok"])


@unittest.skipUnless(rsgrade.status().get("rust") and os.name != "nt", "Rust isn't installed, or Windows")
class TimeoutTest(unittest.TestCase):
    def test_a_timeout_stops_the_programs_children_too(self):
        marker = os.path.join(tempfile.mkdtemp(), "still-running")
        code = (
            "fn main() {\n"
            '    std::process::Command::new("sh")\n'
            f'        .args(["-c", "sleep 3; touch {marker}"])\n'
            "        .spawn()\n"
            "        .unwrap();\n"
            "    loop {\n"
            "        std::thread::sleep(std::time::Duration::from_millis(50));\n"
            "    }\n"
            "}\n"
        )
        old = rsgrade.RUN_SECONDS
        rsgrade.RUN_SECONDS = 1
        try:
            self.assertEqual(rsgrade.run(code)["code"], -1)
        finally:
            rsgrade.RUN_SECONDS = old
        time.sleep(4)
        self.assertFalse(os.path.exists(marker), "the child process outlived the timeout")


del ServerTest  # only the base class here; test_courseapp runs it on its own

if __name__ == "__main__":
    unittest.main()
