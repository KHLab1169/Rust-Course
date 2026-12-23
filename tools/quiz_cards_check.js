// Browser check of missed quiz questions: they come back as flashcards from the next day. Works for both
// courses. Runs on a copy of the course in a temporary folder.
//   usage: node tools/quiz_cards_check.js PORT      (from the repository folder)
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
if (!port) {
  console.error("usage: node tools/quiz_cards_check.js PORT");
  process.exit(2);
}
const html = fs.readFileSync("index.html", "utf8");
const quizzes = JSON.parse(html.match(/id="pycc-content"[^>]*>(.*?)<\/script>/s)[1]).quiz;
const all = Object.entries(quizzes).flatMap(([mod, qs]) =>
  qs.filter((q) => q.pool === "quiz").map((q) => ({ ...q, mod })),
);
const single = all.find((q) => q.type === "single");
const multi = all.find((q) => q.type === "multi");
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

// The page mixes the options, so find them by their text.
const rightTexts = (q) => q.answer.map((k) => q.options[k]);
async function pick(page, texts) {
  for (const text of texts) {
    const n = await page.$$eval(
      ".fc-card .qcopt",
      (list, text) => list.findIndex((b) => b.textContent === text),
      text,
    );
    await page.click(`.fc-card .qcopt[data-n="${n}"]`);
  }
}

async function takingAQuiz(browser, errors) {
  const mod = single.mod;
  const { page, open, progress } = await openCourse(browser, errors, {});
  await open("curriculum");
  await page.evaluate((mod) => {
    const s = document.querySelector('[data-quiz="' + mod + '"]');
    for (let x = s; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
  }, mod);
  await page.click(`[data-act="quizopen"][data-id="${mod}"]`);
  // Everything right except the first question.
  const qs = all.filter((q) => q.mod === mod);
  await page.evaluate(
    ([mod, right]) => {
      document.querySelectorAll('[data-quiz="' + mod + '"] li.q').forEach((li, i) => {
        li.querySelectorAll("label").forEach((l) => {
          if (i > 0 && right[i].includes(l.textContent)) l.querySelector("input").click();
        });
      });
    },
    [mod, qs.map(rightTexts)],
  );
  await page.click(`[data-act="quizsubmit"][data-id="${mod}"]`);
  const missed = Object.keys((await progress()).qm || {});
  check(missed.length === 1 && missed[0] === qs[0].id, `only the missed question is kept (${missed})`);
  check(/tomorrow/.test(await page.textContent("#toast")), "the score says that it comes back");
  await open("review");
  check(/Nothing due\. 1 card in/.test(await page.textContent("#fcpanel")), "it is in the deck, not due yet");
  check(/Quiz questions missed \(1\)/.test(await page.textContent("#mkpanel")), "the notebook lists it");
}

async function answeringACard(browser, errors) {
  const { page, open, progress } = await openCourse(browser, errors, { qm: { [single.id]: day(-1) } });
  const cardKey = "quiz|" + single.id;
  await open("today");
  check(/1 flashcard/.test(await page.textContent(".t-rev")), "Today counts it the next day");
  await open("review");
  await page.click('[data-act="fcstart"]');
  await pick(page, [single.options.find((o) => !rightTexts(single).includes(o))]);
  check(/Not quite/.test(await page.textContent(".fc-card")), "a wrong answer says so");
  let now = await progress();
  check(now.fc[cardKey].box === 0 && now.fc[cardKey].due === day(1), "and the card is back tomorrow");
  check(!(cardKey in now.qc), "it doesn't count as a quick check");
  const learned = { qm: { [single.id]: day(-9) }, fc: { [cardKey]: { box: 1, due: day(0), last: day(-3) } } };
  const second = await openCourse(browser, errors, learned);
  await second.open("review");
  await second.page.click('[data-act="fcstart"]');
  await pick(second.page, rightTexts(single));
  now = await second.progress();
  check(now.fc[cardKey].box === 2 && now.fc[cardKey].due === day(7), "right twice: back in a week");
  check(!/Quiz questions missed/.test(await second.page.textContent("#mkpanel")), "and out of the notebook");
}

async function severalRightAnswers(browser, errors) {
  for (const right of [true, false]) {
    const { page, open, progress } = await openCourse(browser, errors, { qm: { [multi.id]: day(-1) } });
    await open("review");
    await page.click('[data-act="fcstart"]');
    check(await page.isDisabled('.fc-card [data-act="fcpick"]'), "several answers: nothing to check yet");
    await pick(page, right ? rightTexts(multi) : rightTexts(multi).slice(0, 1));
    await page.click('.fc-card [data-act="fcpick"]');
    const box = (await progress()).fc["quiz|" + multi.id].box;
    check(
      box === (right ? 1 : 0),
      `several answers: ${right ? "all of them is right" : "only some is wrong"}`,
    );
  }
}

async function removedQuestions(browser, errors) {
  const { page, open } = await openCourse(browser, errors, { qm: { "no-such-question": day(-1) } });
  await open("review");
  check(/become flashcards here/.test(await page.textContent("#fcpanel")), "a removed question is left out");
}

const PARTS = [takingAQuiz, answeringACard, severalRightAnswers, removedQuestions];

(async () => {
  await refuseBusyPort(port);
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too).
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "quiz-cards-check-"));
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
