// Browser check of Run and Submit, end to end in the real page: a lesson's "Try it" example runs and
// shows its output, the exercise's starter is graded as not done yet, and the model answer passes.
// Works for both courses (the Rust course compiles with rustc through the local server). Runs on a
// copy of the course in a temporary folder, so it never touches your own my-progress.json.
//   usage: node tools/grade_check.js PORT EXERCISE      (from the repository folder)
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const eid = process.argv[3];
if (!port || !eid) {
  console.error("usage: node tools/grade_check.js PORT EXERCISE");
  process.exit(2);
}
const lid = eid.replace(/[a-z]+$/, "");
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
// A program whose output can't come from the example itself.
const PROGRAM =
  course.language === "rs"
    ? 'fn main() {\n    println!("grade check {}", 6 * 7);\n}\n'
    : 'print("grade check", 6 * 7)\n';
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "grade-check-"));
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', work], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + work);
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: work, stdio: "ignore" });
  const browser = await chromium.launch();
  try {
    await new Promise((r) => setTimeout(r, 2500));
    const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(`http://127.0.0.1:${port}/#curriculum`);
    await page.waitForTimeout(2500);
    const found = await page.evaluate((lid) => {
      const d = document.querySelector('details.item[data-item="' + lid + '"]');
      for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
      return !!d;
    }, lid);
    if (!found) throw new Error("no lesson " + lid);
    await page.waitForTimeout(800);
    const item = `details.item[data-item="${lid}"]`;
    // Poll the lesson until test(lesson element) is true, for at most `seconds`.
    const waitFor = async (test, seconds) => {
      for (let i = 0; i < seconds * 4; i++) {
        if (await page.$eval(item, test)) return true;
        await page.waitForTimeout(250);
      }
      return false;
    };

    // 1. Run: the first "Try it" example in the lesson, with a program of our own.
    const tryit = `${item} details.tryit`;
    check((await page.$(tryit)) !== null, `lesson ${lid} has a "Try it" example`);
    if (await page.$(tryit)) {
      await page.$eval(tryit, (d) => (d.open = true));
      await page.fill(`${tryit} .try-ed`, PROGRAM);
      await page.click(`${tryit} [data-act$="tryrun"]`);
      const ran = await waitFor(
        (d) => /grade check 42/.test((d.querySelector("details.tryit .try-out") || {}).textContent || ""),
        150,
      );
      check(ran, "Run shows the program's output");
    }

    // 2. Submit: the starter (every starter fails at least one test), then the model answer.
    const starter = await page.$eval(`[id="ed-${eid}"]`, (t) => t.value);
    const submit = async (code) => {
      await page.$eval(`[id="ed-${eid}"]`, (t, code) => (t.value = code), code);
      await page.click(`[data-act="check"][data-id="${eid}"]`);
    };
    const result = (d) => {
      const box = d.querySelector(".tests");
      return box ? (box.classList.contains("allok") ? "pass" : "fail") : "";
    };
    await submit(starter);
    check(
      await waitFor((d) => !!d.querySelector(".tests") || /doesn't compile/.test(d.innerText), 150),
      "the starter gets a result",
    );
    check((await page.$eval(item, result)) !== "pass", "the starter is not marked as passing");
    const solution = await page.evaluate(
      ([lid, eid]) =>
        JSON.parse(document.getElementById("pycc-content").textContent).lessons[lid].exercises[eid].solution,
      [lid, eid],
    );
    await submit(solution);
    check(await waitFor((d) => !!d.querySelector(".tests.allok"), 150), "the model answer passes every test");

    // 3. Ticking an exercise redraws the whole page; the editor must come out with its own colours, not
    // highlight.js's guess at the language.
    await page.click(`input[data-act="ex"][data-id="${eid}"]`);
    await page.waitForTimeout(500);
    const colours = await page.$eval(`.ed[data-ed="${eid}"] .cm-hl code`, (c) => c.className);
    check(!/hljs|language-/.test(colours), `after ticking, the editor keeps its own colours (${colours})`);
    check(errors.length === 0, `no page errors (${errors.slice(0, 2)})`);
  } finally {
    await browser.close();
    spawnSync("python3", ["start.py", "--stop"], { cwd: work, stdio: "ignore" });
    server.kill();
    fs.rmSync(work, { recursive: true, force: true });
  }
  console.log(problems.length ? `\n${problems.length} PROBLEMS` : "\nALL GOOD");
  process.exit(problems.length ? 1 : 0);
})();
