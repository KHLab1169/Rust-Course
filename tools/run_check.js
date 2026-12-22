// Browser check of the Run button on exercises: it compiles the learner's program on this computer and
// shows what it prints, without grading anything. Only in the Rust course; Python's Run is covered by
// submit_check.js there. Runs on a copy of the course in a temporary folder.
//   usage: node tools/run_check.js PORT EXERCISE TESTS_ONLY      (from the repository folder)
// EXERCISE has automatic tests (11.2c); in TESTS_ONLY the learner's answer is only tests.
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const [eid, testsOnly] = process.argv.slice(3);
if (!port || !eid || !testsOnly) {
  console.error("usage: node tools/run_check.js PORT EXERCISE TESTS_ONLY");
  process.exit(2);
}
const ED = `[id="ed-${eid}"]`;
const RUN = `[data-act="run"][data-id="${eid}"]`;
const OUT = `[data-ed="${eid}"] .console pre`;
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

async function openLesson(browser, errors, id, rust) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => errors.push(e.message));
  // The parts share one server: keep each one's progress in its own browser, not in my-progress.json.
  await page.route("**/api/progress", (route) => route.fulfill({ status: 404, body: "" }));
  if (!rust) await page.route("**/api/rust", (route) => route.fulfill({ json: { rust: false } }));
  await page.goto(`http://127.0.0.1:${port}/#curriculum`);
  await page.waitForTimeout(2000);
  await page.evaluate(
    (lid) => {
      const d = document.querySelector('details.item[data-item="' + lid + '"]');
      for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
    },
    id.replace(/[a-z]+$/, ""),
  );
  await page.waitForTimeout(800);
  return page;
}
// Run a program and wait for its output, which replaces the previous one.
async function run(page, code, start = () => page.click(RUN)) {
  await page.fill(ED, code);
  await page.evaluate((sel) => {
    const old = document.querySelector(sel);
    if (old) old.dataset.old = "1";
  }, OUT);
  await start();
  await page.waitForSelector(OUT + ":not([data-old])", { state: "attached", timeout: 180000 });
  return page.textContent(OUT);
}

async function printsAndErrors(browser, errors) {
  const page = await openLesson(browser, errors, eid, true);
  const hello = 'fn main() {\n    println!("run check {}", 6 * 7);\n}\n';
  check(/^run check 42\n$/.test(await run(page, hello)), "Run shows what the program prints");
  const pages = page.context().pages().length;
  const again = await run(page, hello.replace("6 * 7", "7 * 7"), async () => {
    await page.focus(ED);
    await page.keyboard.press("Control+Enter");
  });
  check(/run check 49/.test(again), "Ctrl+Enter runs it too");
  check(page.context().pages().length === pages, "and doesn't open the Playground");
  check(/run/.test(await page.textContent(`[data-ed="${eid}"] .kbd-tips`)), "the shortcut's tip says run");
  const state = await page.evaluate(() =>
    Object.keys(localStorage).flatMap((k) => {
      const v = JSON.parse(localStorage.getItem(k) || "null");
      return v && v.alog ? [...v.alog, ...Object.keys(v.ex || {})] : [];
    }),
  );
  check(state.length === 0, "nothing is graded");
  check(/printed nothing/.test(await run(page, "fn main() {}\n")), "a silent program says so");
  check(/no fn main/.test(await run(page, "fn one() -> i32 {\n    1\n}\n")), "no main: explained");
  check(/panicked at your code:2/.test(await run(page, "fn main() {\n    panic!();\n}\n")), "a panic shows");
  check(
    /doesn't compile/.test(await run(page, 'fn main() {\n    let n: i32 = "";\n}\n')),
    "so does an error",
  );
  await page.click(`[data-ed="${eid}"] [data-act="gotoline"]`);
  const line = await page.$eval(ED, (t) => t.value.slice(t.selectionStart, t.selectionEnd));
  check(/let n: i32/.test(line), `Go to line selects the line (${line.trim()})`);
  await page.click(`[data-act="conclear"][data-id="${eid}"]`);
  check((await page.$(OUT)) === null, "Clear takes the output away");
}

async function readsInput(browser, errors) {
  const page = await openLesson(browser, errors, eid, true);
  const input = `[id="in-${eid}"]`;
  check((await page.$(input)) === null, "no input box for a program that reads nothing");
  const code =
    "fn main() {\n    for l in std::io::stdin().lines() {\n" +
    '        println!("Hi {}", l.unwrap());\n    }\n}\n';
  await run(page, code);
  await page.fill(input, "Ada\nGrace");
  check(/^Hi Ada\nHi Grace\n$/.test(await run(page, code)), "the program gets what is in the input box");
  check((await page.inputValue(input)) === "Ada\nGrace", "and the input stays for the next run");
}

async function whereItIsNot(browser, errors) {
  const page = await openLesson(browser, errors, testsOnly, true);
  const has = (id) => page.$(`[data-act="run"][data-id="${id}"]`);
  check((await page.$(`[id="ed-${testsOnly}"]`)) !== null, `there is an editor for ${testsOnly}`);
  check((await has(testsOnly)) === null, "no Run where the answer is only tests");
  const online = await openLesson(browser, errors, eid, false);
  check((await online.$(RUN)) === null, "no Run without Rust on this computer");
  check(
    /open in Playground/.test(await online.textContent(`[data-ed="${eid}"] .kbd-tips`)),
    "there Ctrl+Enter still opens the Playground",
  );
}

const PARTS = [printsAndErrors, readsInput, whereItIsNot];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "run-check-"));
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', work], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + work);
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: work, stdio: "ignore" });
  const browser = await chromium.launch();
  const errors = [];
  try {
    await new Promise((r) => setTimeout(r, 2500));
    // Each part has its own browser profile, so they can run at the same time.
    await Promise.all(
      PARTS.map((part) =>
        part(browser, errors).catch((e) => check(false, `${part.name}: ${e.message.split("\n")[0]}`)),
      ),
    );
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
