"""Grade a Rust exercise: compile the learner's code with a hidden test module and run it.

Used by start.py (the local app) and by the authoring harness. Needs rustc on the PATH;
clippy-driver is optional and only feeds the style notes.

grade(code, spec) -> {"tests": [{name, ok, msg, detail}], "error": str, "errline": int}
style(code)       -> [{"line": n, "msg": text}]
"""

import json
import os
import re
import secrets
import shutil
import signal
import subprocess
import tempfile
import threading
from typing import Any

EDITION = "2024"
RUN_SECONDS = 10
# The most output kept from one run. A program stuck in a loop around println! can print gigabytes in
# RUN_SECONDS; it is stopped once it passes this, so the server never holds more than this in memory.
MAX_OUTPUT_BYTES = 1024 * 1024
TOO_MUCH = "[stopped: the program printed over 1 MB (an endless loop around println!?)]"


def _run_capped(
    cmd: list[str], cwd: str, env: dict[str, str] | None = None, stdin: str = ""
) -> tuple[str, str, int | None, str]:
    """Run a compiled program for at most RUN_SECONDS, keeping at most MAX_OUTPUT_BYTES of its output.
    stdin is what it can read, then the end of the input.
    Returns (stdout, stderr, returncode, why) where why is "", "timeout" or "too_much"."""
    # A file rather than a pipe: a program that never reads its input can't block us that way.
    with tempfile.TemporaryFile() as typed:
        typed.write(stdin.encode("utf-8", "replace"))
        typed.seek(0)
        proc = subprocess.Popen(
            cmd,
            cwd=cwd,
            env=env,
            stdin=typed,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            # Its own process group, so programs it starts can be stopped with it.
            start_new_session=os.name != "nt",
        )
    kept = {"stdout": bytearray(), "stderr": bytearray()}
    too_much = threading.Event()

    def drain(name: str, pipe: Any) -> None:
        buf = kept[name]
        while chunk := pipe.read1(64 * 1024):
            buf += chunk
            if len(kept["stdout"]) + len(kept["stderr"]) > MAX_OUTPUT_BYTES:
                too_much.set()
                _stop_all(proc)
                break
        pipe.close()

    readers = [threading.Thread(target=drain, args=(n, getattr(proc, n)), daemon=True) for n in kept]
    for r in readers:
        r.start()
    why = ""
    try:
        proc.wait(timeout=RUN_SECONDS)
    except subprocess.TimeoutExpired:
        why = "timeout"
        _stop_all(proc)
        proc.wait()
    _stop_all(proc)  # anything it started and left running, which would also keep the pipes open
    for r in readers:
        r.join(timeout=5)
    if too_much.is_set():
        why = "too_much"
    text = {n: bytes(b[:MAX_OUTPUT_BYTES]).decode("utf-8", "replace") for n, b in kept.items()}
    return text["stdout"], text["stderr"], proc.returncode, why


def _stop_all(proc: subprocess.Popen) -> None:
    """Stop the program and every process it started."""
    if os.name == "nt":
        if proc.poll() is None:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(proc.pid)], capture_output=True, check=False)
    else:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass  # the group is gone already
    try:
        proc.kill()
    except OSError:
        pass


def tool(name: str) -> str | None:
    path = shutil.which(name)
    if path:
        return path
    home = os.path.join(os.path.expanduser("~"), ".cargo", "bin", name + (".exe" if os.name == "nt" else ""))
    return home if os.path.exists(home) else None


def status() -> dict:
    rustc = tool("rustc")
    if not rustc:
        return {"rust": False}
    try:
        ver = subprocess.run([rustc, "--version"], capture_output=True, text=True, timeout=20).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return {"rust": False}
    return {"rust": True, "version": ver, "clippy": bool(tool("clippy-driver"))}


def fn_name(i: int, name: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")[:40] or "case"
    return f"t{i + 1:02d}_{slug}"


# Each hidden test ends by writing a token of its own to stderr, which the test harness doesn't capture.
# A test counts as passed only if the harness says so and its token arrived: the learner's code can
# print a fake "test ... ok" line, but it doesn't know the tokens, which are new on every run.
VERDICT = [
    "",
    "    struct GraderVerdict(&'static str, bool);",
    "    impl Drop for GraderVerdict {",
    "        fn drop(&mut self) {",
    "            // Runs when the test returns or panics; the bool says whether it should panic.",
    "            if std::thread::panicking() == self.1 {",
    "                use std::io::Write;",
    '                let _ = writeln!(std::io::stderr(), "\\n{}", self.0);',
    "            }",
    "        }",
    "    }",
]


def test_module(spec: dict, tokens: dict[str, str] | None = None) -> str:
    """The hidden tests, as Rust source to append to the learner's code. With tokens ({test function
    name: token}), each test reports its result with its token (see VERDICT)."""
    parts = [
        "",
        "#[cfg(test)]",
        "#[allow(unused_imports, clippy::all)]",
        "mod grader_tests {",
        "    use super::*;",
    ]
    for h in spec.get("prelude", "").splitlines():
        parts.append("    " + h)
    if tokens:
        parts += VERDICT
    for i, case in enumerate(spec["cases"]):
        if case.get("forbid"):
            continue
        parts.append("")
        parts.append("    #[test]")
        if case.get("attrs"):
            parts.append("    " + case["attrs"])
        name = fn_name(i, case["name"])
        parts.append(f"    fn {name}() {{")
        if tokens:
            should_panic = "should_panic" in case.get("attrs", "")
            parts.append(
                f'        let _verdict = GraderVerdict("{tokens[name]}", {str(should_panic).lower()});'
            )
        for line in case["body"].rstrip("\n").split("\n"):
            parts.append("        " + line if line else "")
        parts.append("    }")
    parts.append("}")
    return "\n".join(parts) + "\n"


def _diagnostics(stderr: str) -> list[dict]:
    out = []
    for line in stderr.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("$message_type", "diagnostic") != "diagnostic":
            continue
        out.append(d)
    return out


def _primary_line(d: dict) -> int:
    for s in d.get("spans") or []:
        if s.get("is_primary"):
            return s.get("line_start") or 0
    return 0


def _clean_rendered(text: str | None, src_name: str, learner_lines: tuple[int, int] = (0, 10**9)) -> str:
    """A compiler message with the temporary file's path replaced by where the line really is.

    The grader compiles the learner's code with the hidden tests appended, so an error can point at
    either part. Locations in the learner's lines (learner_lines = (first, last), first exclusive)
    read "your code:<line>:<column>", counted as the learner sees their code; locations in the tests
    read "the course's tests", instead of a line number the learner can't find in their editor."""
    first, last = learner_lines

    def place(match: re.Match[str]) -> str:
        prefix, line, column = match.group(1), int(match.group(2)), match.group(3)
        if first < line <= last:
            return f"{prefix}your code:{line - first}:{column}"
        return f"{prefix}the course's tests"

    text = re.sub(rf"(-->\s*|:::\s*){re.escape(src_name)}:(\d+):(\d+)", place, text or "")
    return text.replace(src_name, "your code").rstrip()


def _assert_detail(text: str) -> tuple[str, list[str]]:
    """Turn a panic message into (headline, detail lines)."""
    m = re.match(r"assertion `left == right` failed(?:: (.*?))?\n\s*left: (.*?)\n\s*right: (.*)", text, re.S)
    if m:
        what, got, want = m.group(1), m.group(2).strip(), m.group(3).strip()
        head = what.strip() if what else "Values differ"
        return head, [f"Expected: {want}", f"Got:      {got}"]
    m = re.match(r"assertion `left != right` failed(?:: (.*?))?\n\s*left: (.*?)\n\s*right: (.*)", text, re.S)
    if m:
        return (m.group(1) or "Values should differ").strip(), [f"Both were: {m.group(2).strip()}"]
    m = re.match(r"assertion failed: (.*)", text, re.S)
    if m:
        return "Check failed", [m.group(1).strip()]
    if text.startswith("not yet implemented"):
        return "Not written yet: replace todo!() with your code", []
    return "Your code panicked: " + text.strip().split("\n")[0], text.strip().split("\n")[1:4]


# A character literal: 'x', '\n', '\'', '\u{1F600}'. Anything else after a ' is a lifetime or a label.
CHAR_LITERAL = re.compile(r"'(?:[^'\\\n]|\\(?:u\{[0-9a-fA-F]{1,6}\}|x[0-9a-fA-F]{2}|.))'")
RAW_STRING = re.compile(r'b?r(#*)"')


def _code_only(code: str) -> str:
    """The code with comments and the contents of string and character literals blanked out (each
    character becomes a space, newlines stay), so the line structure is kept. The quotes remain, so a
    pattern can still look for an empty string."""
    out, i, n = [], 0, len(code)

    def blank(text: str) -> str:
        return re.sub(r"[^\n]", " ", text)

    while i < n:
        if code.startswith("//", i):
            end = code.find("\n", i)
            end = n if end < 0 else end
            out.append(blank(code[i:end]))
            i = end
        elif code.startswith("/*", i):
            depth, j = 1, i + 2  # block comments nest in Rust
            while j < n and depth:
                if code.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif code.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(blank(code[i:j]))
            i = j
        elif (raw := RAW_STRING.match(code, i)) and (
            i == 0 or not (code[i - 1].isalnum() or code[i - 1] == "_")
        ):
            close = '"' + raw.group(1)
            end = code.find(close, raw.end())
            end = n if end < 0 else end
            out.append(code[i : raw.end()] + blank(code[raw.end() : end]) + code[end : end + len(close)])
            i = end + len(close)
        elif code[i] == '"':
            j = i + 1
            while j < n and code[j] != '"':
                j += 2 if code[j] == "\\" else 1
            out.append('"' + blank(code[i + 1 : j]) + '"')
            i = j + 1
        elif code[i] == "'" and (char := CHAR_LITERAL.match(code, i)):
            out.append("'" + blank(char.group(0)[1:-1]) + "'")
            i = char.end()
        else:
            out.append(code[i])
            i += 1
    return "".join(out)


def static_checks(code: str, spec: dict) -> list[dict]:
    """Cases with "forbid": [[regex, message], ...] read the source instead of running it
    (the refactoring exercises use them: the behaviour tests run, and these check the clean-up)."""
    src, out = _code_only(code), []
    for case in spec.get("cases", []):
        if not case.get("forbid"):
            continue
        left = [msg for rx, msg in case["forbid"] if re.search(rx, src, re.M)]
        out.append(
            {
                "name": case["name"],
                "ok": not left,
                "msg": "" if not left else "Still to clean up: " + left[0],
                "detail": ["Also: " + m for m in left[1:4]],
            }
        )
    return out


def _parse_run(
    stdout: str, spec: dict, n_learner: int = 0, tokens: dict[str, str] | None = None, stderr: str = ""
) -> list[dict]:
    names = {fn_name(i, c["name"]): c["name"] for i, c in enumerate(spec["cases"]) if not c.get("forbid")}
    status_of = {}
    for m in re.finditer(r"^test grader_tests::(\w+)(?: - should panic)? \.\.\. (ok|FAILED)", stdout, re.M):
        status_of[m.group(1)] = m.group(2) == "ok"
    if tokens is not None:
        reported = set(stderr.split())
        for fn in list(status_of):
            if status_of[fn] and tokens.get(fn) not in reported:
                del status_of[fn]  # "ok" without the test's token: not from the test, so it didn't finish
    blocks = {}
    for m in re.finditer(
        r"^---- grader_tests::(\w+) stdout ----\n(.*?)(?=^---- grader_tests::|^failures:\s*$|\Z)",
        stdout,
        re.M | re.S,
    ):
        blocks[m.group(1)] = m.group(2)
    unfinished = (
        "Did not finish: the program printed over 1 MB (an endless loop around println!?)"
        if TOO_MUCH in stdout
        else "Did not finish: the program stopped or took too long (an endless loop?)"
    )
    tests = []
    for fn, human in names.items():
        if fn not in status_of:
            tests.append(
                {
                    "name": human,
                    "ok": False,
                    "msg": unfinished,
                    "detail": [],
                }
            )
            continue
        if status_of[fn]:
            tests.append({"name": human, "ok": True, "msg": "", "detail": []})
            continue
        block = blocks.get(fn, "")
        printed, panic = block, ""
        pm = re.search(
            r"^thread '.*?' (?:\(\d+\) )?panicked at ([^\n]*):\n(.*?)(?:\nnote: run with `RUST_BACKTRACE|\Z)",
            block,
            re.M | re.S,
        )
        in_tests = False
        if pm:
            lm = re.search(r"exercise\.rs:(\d+):", pm.group(1))
            in_tests = lm is not None and int(lm.group(1)) > n_learner
            panic = re.split(r"\nstack backtrace:", pm.group(2))[0].strip()
            printed = block[: pm.start()]
        head, detail = _assert_detail(panic) if panic else ("Test failed", [])
        if in_tests and head.startswith("Your code panicked: "):
            head = head[len("Your code panicked: ") :]
        printed = printed.strip("\n")
        if printed:
            lines = printed.split("\n")
            detail = (
                detail
                + ["Your code printed:"]
                + ["  " + ln for ln in lines[:8]]
                + (["  ..."] if len(lines) > 8 else [])
            )
        tests.append({"name": human, "ok": False, "msg": head, "detail": detail})
    return tests


def _build_and_run(
    rustc: str, tmp: str, source: str, n_learner_from: int, n_learner_to: int, with_stderr: bool = False
) -> tuple:
    """Compile source as a test binary and run it. Returns (error_dict or None, stdout), plus stderr
    with with_stderr."""
    src = os.path.join(tmp, "exercise.rs")
    with open(src, "w", encoding="utf-8") as f:
        f.write(source)
    exe = os.path.join(tmp, "tests" + (".exe" if os.name == "nt" else ""))
    cmd = [
        rustc,
        "--edition",
        EDITION,
        "--test",
        "--crate-name",
        "exercise",
        "-A",
        "dead_code",
        "-A",
        "unused",
        "--error-format=json",
        src,
        "-o",
        exe,
    ]
    try:
        cp = subprocess.run(cmd, capture_output=True, text=True, timeout=120, cwd=tmp)
    except subprocess.TimeoutExpired:
        failed: dict = {"error": "Compiling took over 2 minutes and was stopped.", "tests": None}
        return (failed, "", "") if with_stderr else (failed, "")
    errs = [
        d
        for d in _diagnostics(cp.stderr)
        if d.get("level") == "error" and not (d.get("message") or "").startswith("aborting due to")
    ]
    if cp.returncode != 0 or errs:
        mine = [d for d in errs if n_learner_from < _primary_line(d) <= n_learner_to]
        pick = mine or errs
        text = (
            "\n\n".join(
                _clean_rendered(d.get("rendered"), src, (n_learner_from, n_learner_to)) for d in pick[:3]
            )
            or cp.stderr[-2000:]
        )
        line = _primary_line(mine[0]) - n_learner_from if mine else 0
        failed = {"error": text, "errline": line, "tests": None, "compile": True, "yours": bool(mine)}
        return (failed, "", "") if with_stderr else (failed, "")
    os.remove(src)  # the hidden tests' tokens are in it; the learner's code runs next
    out, err, _, why = _run_capped(
        [exe, "--test-threads=1", "--color", "never"], tmp, dict(os.environ, RUST_BACKTRACE="0")
    )
    if why == "timeout":
        out += f"\n[stopped after {RUN_SECONDS} seconds]"
    elif why == "too_much":
        out += "\n" + TOO_MUCH
    return (None, out, err) if with_stderr else (None, out)


def _learner_results(stdout: str) -> dict[str, str]:
    res = {}
    for m in re.finditer(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", stdout, re.M):
        res[m.group(1)] = m.group(2)
    return res


def grade_mutation(code: str, spec: dict, rustc: str, tmp: str) -> dict:
    """The learner writes the tests: they must pass on the real code and fail on every mutant."""
    impl = spec["mutation"]["impl"].rstrip("\n") + "\n\n"
    offset = impl.count("\n")
    err, out = _build_and_run(rustc, tmp, impl + code, offset, offset + code.count("\n") + 1)
    if err:
        err["error"] = "Your tests don't compile yet.\n\n" + err["error"]
        return err
    res = _learner_results(out)
    ran = {k: v for k, v in res.items() if v != "ignored"}
    if not ran:
        return {
            "error": "No tests ran. Write #[test] functions inside a #[cfg(test)] mod tests { use super::*; ... } block.",
            "tests": None,
        }
    failing = [k for k, v in ran.items() if v == "FAILED"]
    tests = [
        {
            "name": spec["cases"][0]["name"],
            "ok": not failing,
            "msg": ""
            if not failing
            else "Some of your tests fail on the correct code, so they expect the wrong thing",
            "detail": ["Failing: " + ", ".join(failing[:6])] if failing else [],
        }
    ]
    for k, mut in enumerate(spec["mutation"]["mutants"]):
        merr, mout = _build_and_run(rustc, tmp, mut["code"].rstrip("\n") + "\n\n" + code, 10**9, 10**9)
        mres = _learner_results(mout) if not merr else {}
        killed = bool(merr) or any(v == "FAILED" for v in mres.values()) or "\n[stopped" in mout
        tests.append(
            {
                "name": spec["cases"][k + 1]["name"],
                "ok": killed and not failing,
                "msg": "" if killed else "All your tests still pass with this bug in the code",
                "detail": []
                if killed
                else ["Add a test with an input where this bug gives a different answer."],
            }
        )
    return {"tests": tests, "error": ""}


def grade(code: str, spec: dict, workdir: str | None = None) -> dict:
    rustc = tool("rustc")
    if not rustc:
        return {
            "error": "Rust isn't installed on this computer, so the tests can't run here. Install it from https://rustup.rs, restart the course, or use Test in Playground.",
            "tests": None,
        }
    tmp = workdir or tempfile.mkdtemp(prefix="rsgrade-")
    try:
        if spec.get("mutation"):
            return grade_mutation(code, spec, rustc, tmp)
        learner = code.rstrip("\n") + "\n"
        n_learner = learner.count("\n")
        tokens = {
            fn_name(i, case["name"]): secrets.token_hex(16)
            for i, case in enumerate(spec["cases"])
            if not case.get("forbid")
        }
        err, out, stderr = _build_and_run(
            rustc, tmp, learner + test_module(spec, tokens), 0, n_learner, with_stderr=True
        )
        if err:
            text = err.get("error", "")
            if err.get("compile") and not err.get("yours"):
                text = (
                    "Your code compiles, but the tests can't use it yet. Check the names, parameter types and "
                    "return type against the specification.\n\n" + text
                )
            if err.get("compile") and err.get("yours"):
                text = "Your code doesn't compile yet.\n\n" + text
            err["error"] = text
            return err
        tests = _parse_run(out, spec, n_learner, tokens, stderr)
        return {"tests": tests + static_checks(code, spec), "error": ""}
    finally:
        if not workdir:
            shutil.rmtree(tmp, ignore_errors=True)


CRATE_HINT = (
    "This looks like it needs an outside crate ({crates}), which a single file can't pull in. "
    "Run it in a Cargo project: cargo new demo, add the crate to Cargo.toml, paste the code into src/main.rs, then cargo run."
)


NO_MAIN = (
    "There is no fn main here, so there is nothing to start. Add one that calls your code and prints the "
    'result, for example:\n\nfn main() {\n    println!("{:?}", your_function(1, 2));\n}\n\n'
    "In an exercise the tests don't mind it: you can leave it in."
)


def run(code: str, workdir: str | None = None, stdin: str = "") -> dict:
    """Compile a whole program and run its main, for the Run buttons on examples and exercises. Code
    without a main but with #[test] functions has its tests run instead.
    Returns {"stdout", "stderr", "error", "errline", "code"}; output is capped at 20,000 characters.
    errline is the line of the first compiler error, or 0."""
    rustc = tool("rustc")
    if not rustc:
        return {
            "error": "Rust isn't installed on this computer. Install it from https://rustup.rs, or use the Playground link."
        }
    # At the start of a line, so that a main in a // comment doesn't count.
    has_main = re.search(r"^\s*(?:pub\s+)?(?:async\s+)?fn\s+main\b", code, re.M)
    if not has_main and "#[test]" not in code:
        return {"error": NO_MAIN}
    tmp = workdir or tempfile.mkdtemp(prefix="rsrun-")
    try:
        src = os.path.join(tmp, "main.rs")
        with open(src, "w", encoding="utf-8") as f:
            f.write(code)
        exe = os.path.join(tmp, "main" + (".exe" if os.name == "nt" else ""))
        cmd = [
            rustc,
            "--edition",
            EDITION,
            "-A",
            "dead_code",
            "-A",
            "unused",
            "--error-format=json",
            src,
            "-o",
            exe,
        ]
        if not has_main:
            cmd.append("--test")
        try:
            cp = subprocess.run(cmd, capture_output=True, text=True, timeout=120, cwd=tmp)
        except subprocess.TimeoutExpired:
            return {"error": "Compiling took over 2 minutes and was stopped."}
        errs = [
            d
            for d in _diagnostics(cp.stderr)
            if d.get("level") == "error" and not (d.get("message") or "").startswith("aborting due to")
        ]
        if cp.returncode != 0 or errs:
            msgs = " ".join(d.get("message") or "" for d in errs)
            if len(errs) == 1 and msgs.startswith("`main` function not found"):
                return {"error": NO_MAIN}  # the one we saw is in a /* comment */
            crates = sorted(
                set(
                    re.findall(
                        r"(?:unresolved import|undeclared crate or module|unresolved module or unlinked crate|cannot find module or crate|can't find crate for) `(\w+)",
                        msgs,
                    )
                )
            )
            crates = [c for c in crates if c not in ("std", "core", "alloc", "crate", "self", "super")]
            text = "\n\n".join(_clean_rendered(d.get("rendered"), src) for d in errs[:3]) or cp.stderr[-2000:]
            if crates:  # a guess: it can also be a misspelt module, so the compiler's own words follow
                hint = CRATE_HINT.format(crates=", ".join(crates))
                return {"error": f"{hint}\n\nThe compiler says:\n\n{text}"}
            line = next((n for n in map(_primary_line, errs) if n), 0)
            return {"error": "It doesn't compile:\n\n" + text, "errline": line}
        args = [] if has_main else ["--test-threads=1", "--color", "never"]
        out, err, code_, why = _run_capped([exe, *args], tmp, dict(os.environ, RUST_BACKTRACE="0"), stdin)
        # A panic says where it happened: in "your code", not in a temporary file.
        out, err = out.replace(src, "your code"), err.replace(src, "your code")
        if why == "timeout":
            err, code_ = f"[stopped after {RUN_SECONDS} seconds]", -1
        elif why == "too_much":
            err, code_ = TOO_MUCH, -1
        return {"stdout": out[:20000], "stderr": err[:20000], "code": code_, "error": ""}
    finally:
        if not workdir:
            shutil.rmtree(tmp, ignore_errors=True)


# Lints that are noise for exercise-sized code.
QUIET = {"dead_code", "clippy::needless_return_in_tests"}


def style(code: str, workdir: str | None = None) -> list[dict]:
    driver = tool("clippy-driver") or tool("rustc")
    if not driver:
        return []
    tmp = workdir or tempfile.mkdtemp(prefix="rsstyle-")
    try:
        src = os.path.join(tmp, "exercise.rs")
        with open(src, "w", encoding="utf-8") as f:
            f.write(code)
        cmd = [
            driver,
            "--edition",
            EDITION,
            "--crate-type",
            "lib",
            "--crate-name",
            "exercise",
            "--emit=metadata",
            "-A",
            "dead_code",
            "--error-format=json",
            src,
            "-o",
            os.path.join(tmp, "libexercise.rmeta"),
        ]
        try:
            cp = subprocess.run(cmd, capture_output=True, text=True, timeout=120, cwd=tmp)
        except subprocess.TimeoutExpired:
            return []
        notes, seen = [], set()
        for d in _diagnostics(cp.stderr):
            if d.get("level") != "warning":
                continue
            code_id = (d.get("code") or {}).get("code") or ""
            if code_id in QUIET:
                continue
            if code_id in ("unused_variables", "unused_mut") and "todo!(" in code:
                continue  # unfinished starter code: these notes would only be noise
            msg = d.get("message") or ""
            if (
                msg.startswith(("unused `#[macro_use]`",))
                or "warning emitted" in msg
                or "warnings emitted" in msg
            ):
                continue
            line = _primary_line(d)
            help_ = ""
            for c in d.get("children") or []:
                hm = c.get("message") or ""
                if c.get("level") != "help" or not hm or hm.startswith("for further information"):
                    continue
                fix = next(
                    (
                        sp.get("suggested_replacement")
                        for sp in c.get("spans") or []
                        if sp.get("suggested_replacement")
                    ),
                    None,
                )
                if fix and len(fix) < 60 and "\n" not in fix:
                    hm = f"{hm}: `{fix}`" if not hm.endswith(":") else f"{hm} `{fix}`"
                help_ = hm
                break
            text = msg + (f" ({help_})" if help_ and help_ not in msg and len(help_) < 120 else "")
            if code_id.startswith("clippy::"):
                text += f" [{code_id}]"
            key = (line, text)
            if key in seen:
                continue
            seen.add(key)
            notes.append({"line": line, "msg": text})
        return sorted(notes, key=lambda n: n["line"])[:8]
    finally:
        if not workdir:
            shutil.rmtree(tmp, ignore_errors=True)


def style_for(code: str, spec: dict | None) -> list[dict]:
    """Style notes for a submission; for test-writing exercises, lint the tests together with the real code."""
    if spec and spec.get("mutation"):
        impl = spec["mutation"]["impl"].rstrip("\n") + "\n\n"
        off = impl.count("\n")
        return [dict(n, line=n["line"] - off) for n in style(impl + code) if n["line"] > off]
    return style(code)


if __name__ == "__main__":
    demo = {
        "cases": [
            {"name": "Adds", "body": 'assert_eq!(add(2, 3), 5, "add(2, 3)");'},
            {"name": "Negative", "body": 'assert_eq!(add(-2, -3), -5, "add(-2, -3)");'},
        ]
    }
    print(json.dumps(grade("pub fn add(a: i32, b: i32) -> i32 { a + b }", demo), indent=1))
    print(json.dumps(grade('pub fn add(a: i32, b: i32) -> i32 { println!("hi"); a - b }', demo), indent=1))
    print(json.dumps(grade("pub fn add(a: i32, b: i32) -> i32 { a + c }", demo), indent=1))
    print(json.dumps(grade("pub fn add(a: i32) -> i32 { a }", demo), indent=1)[:600])
    print(json.dumps(grade("pub fn add(a: i32, b: i32) -> i32 { todo!() }", demo), indent=1))
    print(json.dumps(grade("pub fn add(a: i32, b: i32) -> i32 { loop {} }", demo), indent=1))
    print(
        style(
            "pub fn add(a: i32, b: i32) -> i32 { let x = 5; return a + b; }\npub fn f(v: &Vec<i32>) -> usize { v.len() }"
        )
    )
