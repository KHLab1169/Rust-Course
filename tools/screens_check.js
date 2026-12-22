// Browser check that the overview screens say what is true: Today, the map and the weekly report count
// exercise reviews, the schedule and review buttons open the right page, and a course without exams can
// be completed. Works for both courses. Runs on a copy of the course in a temporary folder, so it never
// touches your own my-progress.json.
//   usage: node tools/screens_check.js PORT         (from the repository folder)
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
const key = fs.readFileSync("page/js/app/core.js", "utf8").match(/^var KEY = "([^"]+)";/m)[1];
const pageHtml = fs.readFileSync("index.html", "utf8");
const pageData = (id) =>
  JSON.parse(pageHtml.match(new RegExp(`<script type="application/json" id="${id}">(.*?)</script>`, "s"))[1]);
const today = new Date().toLocaleDateString("en-CA");
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

// A page in a new browser profile that starts with the given progress.
async function openCourse(browser, errors, state) {
  const page = await (await browser.newContext({ viewport: { width: 1100, height: 900 } })).newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => errors.push(e.message));
  // The parts share one server: keep each one's progress in its own browser, not in my-progress.json.
  await page.route("**/api/progress", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`http://127.0.0.1:${port}/vendor/fonts.css`); // same origin, without the app running
  await page.evaluate(
    ([key, state]) => localStorage.setItem(key, JSON.stringify(state)),
    [key, { startDate: today, ts: Date.now(), ...state }],
  );
  const open = async (view) => {
    await page.goto(`http://127.0.0.1:${port}/#${view}`);
    await page.waitForTimeout(800);
  };
  const text = () => page.$eval("#view", (v) => v.innerText);
  return { page, open, text };
}

async function exerciseReviews(browser, errors) {
  const graded = pageData("pycc-content").grade;
  const lesson = pageData("course-track1")[0].items.find((i) =>
    i.ex.some((e) => graded[e.id] && !graded[e.id].partial),
  );
  const exercise = lesson.ex.find((e) => graded[e.id] && !graded[e.id].partial).id;
  const { page, open, text } = await openCourse(browser, errors, {
    ex: { [exercise]: today },
    xr: { [exercise]: { stage: 0, due: "2020-01-01" } },
  });
  await open("today");
  check(/1 exercise to redo/.test(await text()), "Today: an exercise due for review is counted");
  await open("map");
  check(/1\s+review due today/.test(await text()), "Map: an exercise due for review is counted");
  check(
    await page.$eval(`.pz-leaf[data-id="${lesson.id}"]`, (l) => l.classList.contains("rev")),
    "Map: its lesson is marked",
  );
  await open("progress");
  await page.evaluate(() => document.querySelectorAll("details").forEach((d) => (d.open = true)));
  const button = page.locator('[data-act="reviews"]');
  check((await button.count()) === 1, "Weekly report: an exercise due for review is counted");
  if (await button.count()) {
    await button.click();
    await page.waitForTimeout(300);
    check((await page.evaluate(() => location.hash)) === "#review", "Weekly report: the button opens Review");
  }
}

async function schedule(browser, errors) {
  const { page, open } = await openCourse(browser, errors, {});
  const editing = async () => (await page.locator("#set-time").count()) === 1;
  await open("progress");
  await page.click('[data-act="sched"]');
  await page.waitForTimeout(300);
  check(await editing(), "Progress: Edit schedule opens the schedule");
  if (await editing()) {
    await page.click('[data-act="sched"]');
    await page.waitForTimeout(300);
    check(!(await editing()), "Progress: Done closes it");
  }
  await open("today");
  await open("reminders");
  check(await editing(), "The #reminders address opens the schedule");
}

async function courseWithoutExams(browser, errors) {
  const quizzes = pageData("pycc-content").quiz;
  const module = pageData("course-track2").find((m) => m.id === "a15"); // the only one in its course
  if ((quizzes.a15 || []).some((q) => q.pool === "exam")) throw new Error("a15 has exam questions now");
  const all = (list) => Object.fromEntries(list.map((x) => [x.id, today]));
  const { page, open } = await openCourse(browser, errors, {
    done: all(module.items),
    ex: all(module.items.flatMap((i) => i.ex)),
    quiz: { a15: { best: 80, last: 80, n: 1, at: today } },
  });
  await open("grades");
  const code = course.language === "rs" ? "RS206" : "PY207";
  const row = page.locator("li.course", { hasText: code });
  const shown = (await row.innerText()).replace(/\s+/g, " ");
  // Exercises 100 at 60%, quizzes 80 at 40%.
  check(/A- ?92%/.test(shown), `Grades: ${code}, which has no exams, is completed (${shown.slice(0, 160)})`);
  check(!/Midterm|Final/.test(shown), `Grades: ${code} shows no exams`);
}

const PARTS = [exerciseReviews, schedule, courseWithoutExams];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "screens-check-"));
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', work], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + work);
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: work, stdio: "ignore" });
  const browser = await chromium.launch();
  const errors = [];
  try {
    await new Promise((r) => setTimeout(r, 2500));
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
