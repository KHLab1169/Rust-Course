// Browser check of the hint offer: after three submits that don't pass, the next hint is offered under
// the result. Works for both courses. Runs on a copy of the course in a temporary folder.
//   usage: node tools/hint_check.js PORT EXERCISE      (from the repository folder)
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const eid = process.argv[3]; // one with automatic tests and three hints or more (Python 10.2c, Rust 11.2c)
if (!port || !eid) {
  console.error("usage: node tools/hint_check.js PORT EXERCISE");
  process.exit(2);
}
const lid = eid.replace(/[a-z]+$/, "");
const button = (act) => `[data-act="${act}"][data-id="${eid}"]`;
const OFFER = `[data-ed="${eid}"] .hint-offer`;
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
const appJs = course.app.map((name) => fs.readFileSync(`page/js/app/${name}.js`, "utf8")).join("\n");
const key = appJs.match(/^var KEY = "([^"]+)";/m)[1];
const day = (n) => new Date(Date.now() + n * 86400000).toLocaleDateString("en-CA");
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}
async function openCourse(browser, errors, state) {
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => errors.push(e.message));
  // The parts share one server: keep each one's progress in its own browser, not in my-progress.json.
  await page.route("**/api/progress", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`http://127.0.0.1:${port}/vendor/fonts.css`); // same origin, without the app running
  await page.evaluate(
    ([k, s]) => localStorage.setItem(k, JSON.stringify(s)),
    [key, { startDate: day(0), ts: Date.now(), ...state }],
  );
  const open = async (view) => {
    await page.goto(`http://127.0.0.1:${port}/#${view}`);
    await page.waitForTimeout(1500);
  };
  const progress = () => page.evaluate((k) => JSON.parse(localStorage.getItem(k)), key);
  return { page, open, progress };
}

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
async function openLesson(browser, errors, state) {
  const { page, open, progress } = await openCourse(browser, errors, state);
  await open("curriculum");
  await page.evaluate((lid) => {
    const d = document.querySelector('details.item[data-item="' + lid + '"]');
    for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
  }, lid);
  await page.waitForTimeout(800);
  const submit = async (code) => {
    if (code != null) await page.fill(`[id="ed-${eid}"]`, code);
    await submitted(page, button("check"), () => page.click(button("check")));
  };
  const offered = async () => ((await page.$(OFFER)) ? page.$eval(OFFER, (e) => e.textContent) : "");
  const hints = () => page.$$eval(`li:has(> [data-ed="${eid}"]) .hints li`, (l) => l.length);
  return { page, submit, offered, hints, progress };
}

async function offersTheNextHint(browser, errors) {
  const { page, submit, offered, hints, progress } = await openLesson(browser, errors, {});
  await submit();
  await submit();
  check((await offered()) === "", "no offer after two failed submits");
  await submit();
  check(/Show hint 1 of/.test(await offered()), "the first hint is offered after three");
  await page.click(OFFER + " button");
  await page.waitForTimeout(400);
  check((await progress()).hint[eid] === 1 && (await hints()) === 1, "taking the offer opens the hint");
  check((await offered()) === "", "the offer is gone once it is taken");
  const at = await page.evaluate(() => ({
    hint: document.activeElement.matches(".hints li"),
    top: document.activeElement.getBoundingClientRect().top,
  }));
  check(at.hint && at.top >= 0 && at.top < 900, "the new hint has the focus and is on the screen");
  await submit();
  check((await offered()) === "", "the count starts again after a hint");
}

async function offersTheShapeAfterTheLastHint(browser, errors) {
  const { page, submit, offered, progress } = await openLesson(browser, errors, { hint: { [eid]: 9 } });
  for (let i = 0; i < 3; i++) await submit();
  check(
    /shape of the answer/.test(await offered()),
    "with all hints open, the shape of the answer is offered",
  );
  await page.click(OFFER + " button");
  await page.waitForTimeout(400);
  check((await progress()).skel[eid] === 0, "taking it opens the shape of the answer");
  for (let i = 0; i < 3; i++) await submit();
  check((await offered()) === "", "and after that nothing more is offered");
}

async function aPassEndsIt(browser, errors) {
  const { page, submit, offered } = await openLesson(browser, errors, {});
  for (let i = 0; i < 3; i++) await submit();
  const answer = await page.evaluate(
    ([lid, id]) =>
      JSON.parse(document.getElementById("pycc-content").textContent).lessons[lid].exercises[id].solution,
    [lid, eid],
  );
  await submit(answer);
  check((await offered()) === "", "no offer once the tests pass");
}

async function notWhilePractising(browser, errors) {
  const { page, submit, offered } = await openLesson(browser, errors, {});
  await page.click(button("dbgon"));
  for (let i = 0; i < 3; i++) await submit();
  check((await offered()) === "", "no offer in Find the bug");
}

const PARTS = [offersTheNextHint, offersTheShapeAfterTheLastHint, aPassEndsIt, notWhilePractising];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "hint-check-"));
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
