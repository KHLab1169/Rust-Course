// Browser check that practice never costs learners their own code: Find the bug, Write the tests,
// Interview and exercise reviews each put other code in the editor, and the learner's own code must
// come back, also after a reload. Works for both courses (the Rust course compiles with rustc through
// the local server). Runs on a copy of the course in a temporary folder, so it never touches your own
// my-progress.json.
//   usage: node tools/practice_check.js PORT EXERCISE      (from the repository folder)
// EXERCISE needs a planted bug, hidden buggy versions and full grading (Python 10.2c, Rust 11.2c).
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const eid = process.argv[3];
if (!port || !eid) {
  console.error("usage: node tools/practice_check.js PORT EXERCISE");
  process.exit(2);
}
const lid = eid.replace(/[a-z]+$/, "");
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
const comment = course.language === "rs" ? "//" : "#";
const app = course.language === "rs" ? "rust-course" : "python-course";
// The localStorage keys the page keeps its progress and code drafts under, read from the app's files.
const appJs = course.app.map((name) => fs.readFileSync(`page/js/app/${name}.js`, "utf8")).join("\n");
const key = appJs.match(/^var KEY = "([^"]+)";/m)[1];
const codeKey = appJs.match(/^var CODEKEY = "([^"]+)"/m)[1];
const OWN = `${comment} my own answer\n`;
const TYPED = `${comment} typed while practising\n`;
const today = new Date().toLocaleDateString("en-CA");
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

// A page in a new browser profile that starts with the given progress and code, and what a part does there.
async function openCourse(browser, errors, state, code) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => errors.push(e.message));
  // The parts share one server: keep each one's progress in its own browser, not in my-progress.json.
  await page.route("**/api/progress", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`http://127.0.0.1:${port}/vendor/fonts.css`); // same origin, without the app running
  await page.evaluate(
    ([key, codeKey, state, code]) => {
      localStorage.setItem(key, JSON.stringify(state));
      localStorage.setItem(codeKey, JSON.stringify(code));
    },
    [key, codeKey, { startDate: today, ts: Date.now(), ...state }, code],
  );
  const open = async (view) => {
    await page.goto(`http://127.0.0.1:${port}/#${view}`);
    await page.waitForTimeout(1500);
  };
  const openLesson = async () => {
    await open("curriculum");
    await page.evaluate((lid) => {
      const track = document.querySelector('[data-act="track"][data-v="F"]');
      if (track) track.click();
      const d = document.querySelector('details.item[data-item="' + lid + '"]');
      for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
    }, lid);
    await page.waitForTimeout(800);
  };
  const reload = async () => {
    await page.waitForTimeout(700); // the page saves typing after half a second
    await page.reload();
    await page.waitForTimeout(1500);
  };
  const editor = (id = eid) => page.$eval(`[id="ed-${id}"]`, (t) => t.value);
  const type = (text, id = eid) => page.fill(`[id="ed-${id}"]`, text);
  const press = (act, id = eid) => page.click(`[data-act="${act}"][data-id="${id}"]`);
  const saved = async (id = eid) => {
    await page.waitForTimeout(700);
    return page.evaluate(([k, id]) => JSON.parse(localStorage.getItem(k) || "{}")[id], [codeKey, id]);
  };
  const progress = () => page.evaluate((k) => JSON.parse(localStorage.getItem(k) || "{}"), key);
  // Submit what the editor holds and wait until the grader has answered.
  const submit = async (id = eid) => {
    const before = ((await progress()).alog || []).length;
    await press("check", id);
    await page
      .waitForFunction(
        (id) => {
          const b = document.querySelector(`[data-act="check"][data-id="${id}"]`);
          return b && b.disabled;
        },
        id,
        { timeout: 5000 },
      )
      .catch(() => {});
    await page.waitForFunction(
      (id) => {
        const b = document.querySelector(`[data-act="check"][data-id="${id}"]`);
        return b && !b.disabled;
      },
      id,
      { timeout: 180000 },
    );
    await page.waitForTimeout(500);
    return ((await progress()).alog || []).length - before;
  };
  const solutionOf = (id) =>
    page.evaluate(
      ([lid, id]) =>
        JSON.parse(document.getElementById("pycc-content").textContent).lessons[lid].exercises[id].solution,
      [id.replace(/[a-z]+$/, ""), id],
    );

  return { page, open, openLesson, reload, editor, type, press, saved, progress, submit, solutionOf };
}

// Find the bug
async function findTheBug(browser, errors) {
  const { openLesson, reload, editor, type, press, saved, progress, submit, solutionOf } = await openCourse(
    browser,
    errors,
    {},
    { [eid]: OWN },
  );
  await openLesson();
  await press("dbgon");
  const buggy = await editor();
  check(buggy !== OWN, "Find the bug: the editor shows the planted bug");
  await type(buggy + TYPED);
  check((await saved()) === OWN, "Find the bug: the saved answer is still the learner's own");
  await reload();
  await openLesson();
  check((await editor()) === OWN, "Find the bug: own code is back after a reload");
  await press("dbgon");
  await press("dbgoff");
  check((await editor()) === OWN, "Find the bug: Back to my code brings own code back");
  await press("dbgon");
  check((await submit()) === 0, "Find the bug: submitting the bug isn't a failed attempt at the exercise");
  await type(await solutionOf(eid));
  await submit();
  let now = await progress();
  check(!!(now.dbg || {})[eid], "Find the bug: fixing it is recorded");
  check(!(now.ex || {})[eid], "Find the bug: fixing it doesn't tick off the exercise");
  check(
    (await editor()) === OWN && (await saved()) === OWN,
    "Find the bug: own code is back after fixing it",
  );
}

// Find the bug, on an exercise that was solved before
async function findTheBugAgain(browser, errors) {
  const { openLesson, type, press, progress, submit, solutionOf } = await openCourse(browser, errors, {}, {});
  await openLesson();
  await type(await solutionOf(eid));
  await submit();
  check(!!((await progress()).ex || {})[eid], "Submit: the model answer still ticks off the exercise");
  await press("dbgon");
  await submit();
  check(
    !((await progress()).dbg || {})[eid],
    "Find the bug: on a solved exercise, the unfixed bug isn't a fix",
  );
}

// Write the tests
async function writeTheTests(browser, errors) {
  const { openLesson, reload, editor, type, press, saved } = await openCourse(
    browser,
    errors,
    {},
    { [eid]: OWN },
  );
  await openLesson();
  await press("wton");
  await type(TYPED);
  check((await saved()) === OWN, "Write the tests: the saved answer is still the learner's own");
  await reload();
  await openLesson();
  check((await editor()) === OWN, "Write the tests: own code is back after a reload");
  await press("wton");
  check((await editor()) === TYPED, "Write the tests: the tests typed before the reload are kept too");
  await press("wtoff");
  check((await editor()) === OWN, "Write the tests: Back to my code brings own code back");
}

// Exercise review, started twice
async function reviewTwice(browser, errors) {
  const review = { ex: { [eid]: today }, xr: { [eid]: { stage: 0, due: "2020-01-01" } } };
  const { page, open, editor, type, press, saved } = await openCourse(browser, errors, review, {
    [eid]: OWN,
  });
  await open("review");
  await press("revstart");
  await page.waitForTimeout(800);
  check((await editor()) !== OWN, "Review: starts from the starter code");
  await type(TYPED);
  await open("review");
  await press("revstart");
  await page.waitForTimeout(800);
  check((await editor()) === TYPED, "Review: starting it again continues it");
  await type(TYPED + TYPED);
  await press("revcancel");
  check((await editor()) === OWN && (await saved()) === OWN, "Review: stopping restores the earlier answer");
}

// Interview, on the first chapter
async function interview(browser, errors) {
  const chapter = JSON.parse(
    fs.readFileSync("index.html", "utf8").match(/id="course-track1">(.*?)<\/script>/s)[1],
  )[0].items.map((i) => ({ id: i.id, ex: (i.ex || []).map((e) => e.id) }));
  const done = Object.fromEntries(chapter.map((i) => [i.id, today]));
  const owned = Object.fromEntries(chapter.flatMap((i) => i.ex).map((id) => [id, OWN]));
  const { page, open, reload, editor, type, saved, submit, solutionOf } = await openCourse(
    browser,
    errors,
    { done },
    owned,
  );
  await open("review");
  await page.click('[data-act="ivstart"]');
  await page.waitForTimeout(1000);
  const current = () => page.$eval(".iv-on textarea.code-ed", (t) => t.dataset.code);
  const first = await current();
  check((await editor(first)) !== OWN, "Interview: starts from the starter code");
  const answer = await solutionOf(first);
  await type(answer, first);
  await submit(first);
  await page.click('[data-act="ivgo"][data-d="1"]');
  await page.waitForTimeout(1000);
  const second = await current();
  await type(TYPED, second);
  check((await saved(second)) === OWN, "Interview: the saved answer is still the learner's own");
  check((await saved(first)) === answer, "Interview: a first solution is kept as the answer");
  await reload();
  check((await saved(second)) === OWN, "Interview: own code is still there after a reload");
  await open("review");
  await page.click('[data-act="ivstart"]');
  await page.waitForTimeout(1000);
  const again = await current();
  const mine = await saved(again);
  await type(TYPED, again);
  await page.click('[data-act="ivend"]');
  await page.click('[data-act="ivclose"]');
  check((await saved(again)) === mine, "Interview: finishing brings own code back");
}

// Importing a backup while practising
async function importBackup(browser, errors) {
  const { page, openLesson, type, press, saved } = await openCourse(browser, errors, {}, { [eid]: OWN });
  await openLesson();
  await press("dbgon");
  await type(TYPED);
  const imported = `${comment} from the backup\n`;
  await page.evaluate(() => (location.hash = "#options"));
  await page.waitForTimeout(800);
  await page.setInputFiles('input[type="file"]', {
    name: "backup.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ app, state: { startDate: today }, code: { [eid]: imported } })),
  });
  await page.click('#importbox [data-act="importgo"]');
  check((await saved()) === imported, "Import: the backup's code is loaded, also while practising");
}

const PARTS = [findTheBug, findTheBugAgain, writeTheTests, reviewTwice, interview, importBackup];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "practice-check-"));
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
    await Promise.all(PARTS.map((part) => part(browser, errors)));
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
