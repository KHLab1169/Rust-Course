// Browser check for learners who use only the keyboard or a screen reader: Tab can leave the editor, a
// submit keeps the cursor, the undo history and the focus, and the result is announced. Works for both
// courses. Runs on a copy of the course in a temporary folder, so it never touches your own
// my-progress.json.
//   usage: node tools/keyboard_check.js PORT EXERCISE      (from the repository folder)
// EXERCISE needs automatic tests and a hint (Python 10.2c, Rust 11.2c).
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const eid = process.argv[3];
if (!port || !eid) {
  console.error("usage: node tools/keyboard_check.js PORT EXERCISE");
  process.exit(2);
}
const lid = eid.replace(/[a-z]+$/, "");
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
const comment = course.language === "rs" ? "//" : "#";
const ED = `[id="ed-${eid}"]`;
const button = (act) => `[data-act="${act}"][data-id="${eid}"]`;
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

async function openCourse(browser, errors, view) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => errors.push(e.message));
  // The parts share one server: keep each one's progress in its own browser, not in my-progress.json.
  await page.route("**/api/progress", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`http://127.0.0.1:${port}/#${view}`);
  await page.waitForTimeout(1500);
  if (view === "curriculum") {
    await page.evaluate((lid) => {
      const d = document.querySelector('details.item[data-item="' + lid + '"]');
      for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
    }, lid);
    await page.waitForTimeout(800);
  }
  return page;
}
const focused = (page, selector) => page.evaluate((s) => document.activeElement.matches(s), selector);
const value = (page, selector = ED) => page.$eval(selector, (t) => t.value);
// Do something that submits, and wait until the grader has answered. Submit is off while it works, which
// can be for a few milliseconds only, so the page itself watches for it.
async function submitted(page, selector, act) {
  await page.evaluate((selector) => {
    window.graded = new Promise((resolve, reject) => {
      let working = false;
      const observer = new MutationObserver(() => {
        const button = document.querySelector(selector);
        if (button && button.disabled) working = true;
        else if (button && working) {
          observer.disconnect();
          resolve();
        }
      });
      observer.observe(document.body, { childList: true, subtree: true, attributes: true });
      setTimeout(() => reject(new Error("no answer from the grader")), 180000);
    });
    window.graded.catch(() => {});
  }, selector);
  await act();
  await page.evaluate(() => window.graded);
  await page.waitForTimeout(700); // the style notes redraw the lesson once more
}

async function leaveTheEditor(browser, errors) {
  const page = await openCourse(browser, errors, "curriculum");
  await page.focus(ED);
  const before = await value(page);
  await page.keyboard.press("Tab");
  check((await focused(page, ED)) && (await value(page)) !== before, "Tab in the editor indents");
  const indented = await value(page);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Tab");
  check(!(await focused(page, ED)) && (await value(page)) === indented, "Esc, then Tab leaves the editor");
  await page.focus(ED);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Shift+Tab");
  check(!(await focused(page, ED)), "Esc, then Shift+Tab leaves it backwards");
  await page.focus(ED);
  await page.keyboard.press("Escape");
  await page.keyboard.type("x");
  await page.keyboard.press("Tab");
  check(await focused(page, ED), "typing after Esc makes Tab indent again");
}

async function submitKeepsTheEditor(browser, errors) {
  const page = await openCourse(browser, errors, "curriculum");
  await page.focus(ED);
  await page.keyboard.press("Control+a");
  await page.keyboard.type(`${comment} one two`);
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  const caret = () => page.$eval(ED, (t) => t.selectionStart);
  const at = await caret();
  await submitted(page, button("check"), () => page.keyboard.press("Control+Shift+Enter"));
  check((await focused(page, ED)) && (await caret()) === at, "submit: the cursor stays where it was");
  const said = await page.evaluate(() => (document.getElementById("announce") || {}).textContent || "");
  check(
    /tests passed|No test result/.test(said),
    `submit: a result that isn't a pass is announced (${said})`,
  );
  await page.keyboard.press("Control+z");
  check((await value(page)) !== `${comment} one two`, "submit: Ctrl+Z still undoes what was typed before");
  await page.keyboard.press("Control+Shift+z");
  check((await value(page)) === `${comment} one two`, "submit: and redo brings it back");
  check((await page.$$(`${ED}`)).length === 1, "submit: there is still one editor");
  const toolbars = await page.$eval(
    ED,
    (t) => t.closest(".ed").querySelectorAll(".kbd-tips, .edtools").length,
  );
  check(toolbars === 2, "submit: the editor has its toolbar once");
}

async function buttonsKeepTheFocus(browser, errors) {
  const page = await openCourse(browser, errors, "curriculum");
  await page.focus(button("check"));
  await submitted(page, button("check"), () => page.keyboard.press("Enter"));
  check(await focused(page, button("check")), "Submit button: has the focus again after the result");
  await page.focus(button("hint"));
  await page.keyboard.press("Enter");
  await page.waitForTimeout(300);
  const inLesson = await page.evaluate(
    (lid) => !!document.activeElement.closest('[data-body="' + lid + '"]'),
    lid,
  );
  check(inLesson, "Hint button: the focus stays in the lesson");
  await page.focus(ED);
  await page.keyboard.press("Control+a");
  await page.keyboard.type(`${comment} typed`);
  await page.focus(button("sol"));
  await page.keyboard.press("Enter");
  await page.waitForTimeout(300);
  check(await focused(page, button("sol")), "Model answer button: keeps the focus");
  await page.focus(ED);
  await page.keyboard.press("Control+z");
  check((await value(page)) !== `${comment} typed`, "Model answer button: Ctrl+Z still works in the editor");
}

async function tryItKeepsItsCode(browser, errors) {
  const page = await openCourse(browser, errors, "curriculum");
  const box = `[data-body="${lid}"] textarea.try-ed`;
  if (!(await page.$(box))) return; // this course has none in the lesson
  await page.$eval(box, (t) => {
    for (let x = t; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
  });
  await page.fill(box, `${comment} my change`);
  await page.click(button("hint"));
  await page.waitForTimeout(300);
  check((await value(page, box)) === `${comment} my change`, "Try it: changes stay when a hint opens");
}

async function searchGivesTheFocusBack(browser, errors) {
  const page = await openCourse(browser, errors, "today");
  await page.focus('[data-act="display"]');
  await page.keyboard.press("Control+k");
  await page.waitForTimeout(300);
  check(await focused(page, "#pal-q"), "search: opens with the focus in its box");
  await page.keyboard.press("Escape");
  check(await focused(page, '[data-act="display"]'), "search: closing it gives the focus back");
}

async function importIsReachable(browser, errors) {
  const page = await openCourse(browser, errors, "options");
  let reached = false;
  for (let i = 0; i < 150 && !reached; i++) {
    await page.keyboard.press("Tab");
    reached = await focused(page, "#imp");
  }
  check(reached, "options: Tab reaches Import progress");
}

async function interviewKeepsTheProblem(browser, errors) {
  const page = await openCourse(browser, errors, "today");
  const chapter = JSON.parse(
    fs.readFileSync("index.html", "utf8").match(/id="course-track1">(.*?)<\/script>/s)[1],
  )[0].items.map((i) => i.id);
  const appJs = course.app.map((name) => fs.readFileSync(`page/js/app/${name}.js`, "utf8")).join("\n");
  const key = appJs.match(/^var KEY = "([^"]+)";/m)[1];
  const today = new Date().toLocaleDateString("en-CA");
  await page.goto(`http://127.0.0.1:${port}/vendor/fonts.css`); // same origin, without the app running
  await page.evaluate(
    ([k, s]) => localStorage.setItem(k, JSON.stringify(s)),
    [key, { startDate: today, ts: Date.now(), done: Object.fromEntries(chapter.map((id) => [id, today])) }],
  );
  await page.goto(`http://127.0.0.1:${port}/#review`);
  await page.waitForTimeout(1500);
  await page.click('[data-act="ivstart"]');
  await page.waitForTimeout(1000);
  const id = await page.$eval(".iv-on textarea.code-ed", (t) => t.dataset.code);
  const submit = `[data-act="check"][data-id="${id}"]`;
  await submitted(page, submit, () => page.click(submit));
  check(await page.isVisible(`[id="ed-${id}"]`), "interview: the problem is still on show after a submit");
}

async function focusModeGoesOn(browser, errors) {
  const page = await openCourse(browser, errors, "curriculum");
  const lesson = (id) => `details.item[data-item="${id}"]`;
  const next = `${lesson(lid)} .nextl`;
  await page.click(`${lesson(lid)} .focusbtn`);
  await page.focus(`[data-act="complete"][data-id="${lid}"]`);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(300);
  check(await page.isVisible(next), "focus mode: a completed lesson still shows Next lesson");
  check(await focused(page, next), "focus mode: and Next lesson has the focus");
  const nextId = await page.$eval(next, (b) => b.dataset.id);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(500);
  check(
    (await page.isVisible(`${lesson(nextId)} .ibody`)) && !(await page.isVisible(lesson(lid))),
    "focus mode: Next lesson shows the next lesson, and only that one",
  );
}

const PARTS = [
  leaveTheEditor,
  submitKeepsTheEditor,
  buttonsKeepTheFocus,
  tryItKeepsItsCode,
  searchGivesTheFocusBack,
  importIsReachable,
  interviewKeepsTheProblem,
  focusModeGoesOn,
];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "keyboard-check-"));
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', work], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + work);
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: work, stdio: "ignore" });
  const browser = await chromium.launch();
  const errors = [];
  try {
    await new Promise((r) => setTimeout(r, 2500));
    // Each part has its own browser profile, so they can run at the same time. One that breaks off is a
    // problem of its own and doesn't hide what the others find.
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
