// Browser check of saved progress: a damaged, hostile or foreign progress file must not break the page,
// run code from the file, or replace progress without asking. Runs the real app on a copy of the course
// in a temporary folder, so it never touches your own my-progress.json.
//   usage: node tools/progress_check.js PORT         (from the repository folder)
const { chromium } = require("playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const course = JSON.parse(fs.readFileSync("page/course.json", "utf8"));
const app = course.language === "rs" ? "rust-course" : "python-course";
const other = app === "rust-course" ? "python-course" : "rust-course";
// The localStorage keys the page keeps its progress and code drafts under, read from the app's files.
const appJs = course.app.map((name) => fs.readFileSync(`page/js/app/${name}.js`, "utf8")).join("\n");
const key = appJs.match(/^var KEY = "([^"]+)";/m)[1];
const codeKey = appJs.match(/^var CODEKEY = "([^"]+)"/m)[1];
const firstLesson = "1.1";
// A value that runs script if the page ever puts it into HTML unescaped.
const ATTACK = '"><img src=x onerror="window.__ran=(window.__ran||[]).concat(1)">';

// Every field of the saved state with a hostile value in it.
function hostileState() {
  const d = "2026-12-01";
  return {
    startDate: ATTACK,
    days: [ATTACK, 1],
    minutes: ATTACK,
    time: ATTACK,
    done: { [firstLesson]: ATTACK, [ATTACK]: d },
    ex: { "1.1a": ATTACK, [ATTACK]: d },
    notes: { [firstLesson]: ATTACK + "</textarea>" + ATTACK },
    log: { [d]: ATTACK, [ATTACK]: 1 },
    rev: { [firstLesson]: { stage: ATTACK, due: ATTACK } },
    hint: { "1.1a": ATTACK },
    peek: { "1.1a": ATTACK },
    qc: { [firstLesson + "|0"]: ATTACK, [ATTACK]: 1 },
    qcOut: { [ATTACK]: 1 },
    qm: { [ATTACK]: d, "c1-01": ATTACK },
    chk: { "1.1a": [ATTACK] },
    alog: [ATTACK, [d, ATTACK, 1, 2, ATTACK]],
    exam: { "X-mid": { best: ATTACK, last: ATTACK, n: ATTACK, at: ATTACK, secs: ATTACK } },
    auto: { "1.1a": { p: ATTACK, t: ATTACK, at: ATTACK } },
    quiz: { c1: { best: ATTACK, last: ATTACK, n: ATTACK, at: ATTACK } },
    fc: { [ATTACK]: { box: ATTACK, due: ATTACK, last: ATTACK } },
    ta: { "1.1a": { score: ATTACK, last: ATTACK, at: ATTACK } },
    wt: { "1.1a": ATTACK },
    wtc: { "1.1a": ATTACK },
    dbg: { "1.1a": ATTACK },
    skel: { [firstLesson]: ATTACK },
    ivlog: [{ d: ATTACK, n: ATTACK, p: ATTACK, m: ATTACK }],
    path: ATTACK,
    track: ATTACK,
    mapTrack: ATTACK,
    wgoal: ATTACK,
    lvf: ATTACK,
    last: ATTACK,
    taOff: ATTACK,
    ts: Date.now(),
  };
}
// Valid JSON, wrong shapes: once made the page throw on every start.
const MALFORMED = {
  done: null,
  ex: "x",
  log: null,
  alog: 5,
  days: null,
  time: 7,
  rev: [1],
  quiz: { c1: null },
};
const VIEWS = ["today", "plan", "curriculum", "map", "review", "progress", "grades", "options", "control"];

const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

async function visitAll(page) {
  let text = 0;
  for (const view of VIEWS) {
    await page.goto(`http://127.0.0.1:${port}/#${view}`);
    await page.waitForTimeout(400);
    if (view === "curriculum")
      await page.evaluate(() => document.querySelectorAll("details").forEach((d) => (d.open = true)));
    text = Math.min(
      text || 1e9,
      await page.evaluate(() => (document.querySelector("main") || {}).innerText?.length || 0),
    );
  }
  return text;
}

// Click a button, or record that it isn't there (rather than stop the whole check).
async function press(page, selector) {
  try {
    await page.click(selector, { timeout: 3000 });
  } catch (e) {
    check(false, `there is a ${selector} button to press`);
  }
}

async function importFile(page, folder, backup) {
  const file = path.join(folder, "..", "import.json");
  fs.writeFileSync(file, JSON.stringify(backup));
  await page.goto(`http://127.0.0.1:${port}/#options`);
  await page.waitForTimeout(600);
  await page.setInputFiles("#imp", file);
  await page.waitForTimeout(600);
}

(async () => {
  await refuseBusyPort(port);
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "progress-check-"));
  const folder = path.join(work, "course");
  // The files git tracks, as they are in the working folder (so uncommitted changes are checked too),
  // without my-progress.json or anything else git doesn't track.
  fs.mkdirSync(folder);
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', folder], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + folder);
  const disk = path.join(folder, "my-progress.json");
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: folder, stdio: "ignore" });
  const browser = await chromium.launch();
  try {
    await new Promise((r) => setTimeout(r, 2500));
    const fresh = async (stored) => {
      const ctx = await browser.newContext();
      const page = await ctx.newPage();
      const errors = [];
      page.on("pageerror", (e) => errors.push(e.message));
      if (stored !== undefined)
        await page.addInitScript(([k, v]) => localStorage.setItem(k, v), [key, stored]);
      return { ctx, page, errors };
    };
    const ran = (page) => page.evaluate(() => (window.__ran || []).length);
    const saved = (page) => page.evaluate((k) => JSON.parse(localStorage.getItem(k) || "{}"), key);

    // 1. Hostile values in this browser's storage: nothing runs, every view still shows.
    let t = await fresh(JSON.stringify(hostileState()));
    let shown = await visitAll(t.page);
    check((await ran(t.page)) === 0, "hostile saved state: no script from it runs in any view");
    check(
      shown > 50 && t.errors.length === 0,
      `hostile saved state: every view renders (errors: ${t.errors.slice(0, 2)})`,
    );
    await t.ctx.close();

    // 2. Malformed saved state (valid JSON, wrong types): the page still starts.
    t = await fresh(JSON.stringify(MALFORMED));
    shown = await visitAll(t.page);
    check(
      shown > 50 && t.errors.length === 0,
      `malformed saved state: every view renders (errors: ${t.errors.slice(0, 2)})`,
    );
    await t.ctx.close();

    // 3. Damaged my-progress.json on disk, newer than the browser's copy.
    fs.writeFileSync(
      disk,
      JSON.stringify({
        app,
        version: 1,
        state: Object.assign({}, MALFORMED, hostileState(), { ts: Date.now() + 1e6 }),
      }),
    );
    t = await fresh();
    shown = await visitAll(t.page);
    check((await ran(t.page)) === 0, "hostile my-progress.json: no script from it runs");
    check(
      shown > 50 && t.errors.length === 0,
      `hostile my-progress.json: every view renders (errors: ${t.errors.slice(0, 2)})`,
    );
    await t.ctx.close();
    fs.writeFileSync(
      disk,
      JSON.stringify({ app, version: 1, state: { done: { [firstLesson]: "2026-12-01" }, ts: 1 }, code: {} }),
    );

    // 4. Import: the other course's file is refused; a file is only loaded after "Replace my progress".
    t = await fresh();
    await t.page.goto(`http://127.0.0.1:${port}/`);
    await t.page.waitForTimeout(1500);
    const before = JSON.stringify((await saved(t.page)).done);
    await importFile(t.page, folder, {
      app: other,
      version: 1,
      state: { done: { 9.9: "2026-12-01" }, ts: 5 },
      code: {},
    });
    check(
      JSON.stringify((await saved(t.page)).done) === before,
      "import: another course's file changes nothing",
    );
    check(await t.page.isHidden("#importbox"), "import: another course's file isn't offered for loading");

    await importFile(t.page, folder, {
      app,
      version: 1,
      state: { done: { 1.2: "2026-12-02" }, ts: 5 },
      code: {},
    });
    check(await t.page.isVisible("#importbox"), "import: asks before replacing progress");
    check(
      JSON.stringify((await saved(t.page)).done) === before,
      "import: nothing replaced before confirming",
    );
    await press(t.page, '[data-act="importcancel"]');
    check(JSON.stringify((await saved(t.page)).done) === before, "import: Cancel keeps the current progress");

    await importFile(t.page, folder, { version: 1, state: { done: { 1.2: "2026-12-02" }, ts: 5 }, code: {} });
    await press(t.page, '[data-act="importgo"]');
    await t.page.waitForTimeout(1500);
    check(
      JSON.stringify((await saved(t.page)).done) === '{"1.2":"2026-12-02"}',
      "import: an old backup without 'app' loads after confirming",
    );
    check(
      JSON.parse(fs.readFileSync(disk, "utf8")).state.done["1.2"] === "2026-12-02",
      "import: the loaded progress is saved to my-progress.json",
    );

    // Every write of the code drafts holds all of them, so an import must not write once per exercise.
    const ids = Object.keys(
      JSON.parse(fs.readFileSync("index.html", "utf8").match(/id="pycc-content"[^>]*>(.*?)<\/script>/s)[1])
        .grade,
    );
    const imported = Object.fromEntries(ids.map((eid) => [eid, "imported " + eid]));
    await t.page.evaluate((k) => {
      const write = Storage.prototype.setItem;
      window.__codeWrites = 0;
      Storage.prototype.setItem = function (name, value) {
        if (name === k) window.__codeWrites++;
        return write.call(this, name, value);
      };
    }, codeKey);
    await importFile(t.page, folder, { app, version: 1, state: { ts: 6 }, code: imported });
    await press(t.page, '[data-act="importgo"]');
    await t.page.waitForTimeout(1500);
    const writes = await t.page.evaluate(() => window.__codeWrites);
    check(writes === 1, `import: the code of ${ids.length} exercises is written once (${writes})`);
    const kept = await t.page.evaluate((k) => JSON.parse(localStorage.getItem(k)), codeKey);
    const onDisk = JSON.parse(fs.readFileSync(disk, "utf8")).code;
    check(
      ids.every((eid) => kept[eid] === imported[eid] && onDisk[eid] === imported[eid]),
      "import: and all of it is kept, in the browser and in my-progress.json",
    );

    await importFile(t.page, folder, { app, version: 1, state: hostileState(), code: { "1.1a": ATTACK } });
    await press(t.page, '[data-act="importgo"]');
    await t.page.waitForTimeout(800);
    shown = await visitAll(t.page);
    check((await ran(t.page)) === 0 && shown > 50, "import: a hostile file loads harmlessly");
    await importFile(t.page, folder, { app, state: MALFORMED });
    await press(t.page, '[data-act="importgo"]');
    t.errors.length = 0;
    await t.page.reload();
    shown = await visitAll(t.page);
    check(
      shown > 50 && t.errors.length === 0,
      `import: a malformed file doesn't break the page (errors: ${t.errors.slice(0, 2)})`,
    );
    await t.ctx.close();

    // 5. Continue returns to the unfinished lesson the learner was last in, also after a reload.
    fs.writeFileSync(disk, JSON.stringify({ app, version: 1, state: { ts: 1 }, code: {} }));
    t = await fresh();
    const go = async (view) => {
      await t.page.goto(`http://127.0.0.1:${port}/#${view}`);
      await t.page.waitForTimeout(700);
    };
    const card = () => t.page.$eval("article.next", (a) => a.innerText);
    const heading = (lid) => `details.item[data-item="${lid}"] > summary`;
    // The page and the saved progress agree on where Continue goes, after a reload too.
    const continues = async (lid, what) => {
      await t.page.reload();
      await go("today");
      const text = await card();
      await press(t.page, '.navact [data-act="continue"]');
      await t.page.waitForTimeout(500);
      const open = await t.page.$eval(`details.item[data-item="${lid}"]`, (d) => d.open).catch(() => false);
      check(text.includes(lid + " ") && open, `continue: ${what}`);
      return text;
    };
    await go("today");
    check(/up next/i.test(await card()), "continue: a new learner sees the first lesson as up next");
    await go("curriculum");
    await press(t.page, '[data-act="track"][data-v="A"]');
    const [first, second] = await t.page.$$eval("details.item", (all) => all.map((d) => d.dataset.item));
    await t.page.evaluate((lid) => {
      for (
        let x = document.querySelector(`details.item[data-item="${lid}"]`).parentElement;
        x;
        x = x.parentElement
      )
        if (x.tagName === "DETAILS") x.open = true;
    }, first);
    await press(t.page, heading(first));
    const shownCard = await continues(first, `opening ${first} makes it the lesson to continue`);
    check(shownCard.includes(firstLesson + " "), "continue: Today also names the next lesson on the path");
    await press(t.page, `[data-act="complete"][data-id="${first}"]`);
    await continues(second, `finishing ${first} moves on to ${second}`);
    await t.page.keyboard.press("Escape"); // leaves focus mode, which hides the other lessons
    await t.page.waitForTimeout(400);
    await press(t.page, heading(first));
    await continues(second, "looking something up in a finished lesson doesn't move it back");
    await t.ctx.close();

    // 6. Two tabs: each one's changes survive the other's saves.
    fs.writeFileSync(disk, JSON.stringify({ app, version: 1, state: { ts: 1 }, code: {} }));
    const ctx = await browser.newContext();
    const openLesson = async (lid) => {
      const page = await ctx.newPage();
      await page.goto(`http://127.0.0.1:${port}/#curriculum`);
      await page.waitForTimeout(1500);
      await page.evaluate((lid) => {
        const d = document.querySelector('details.item[data-item="' + lid + '"]');
        for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
      }, lid);
      await page.waitForTimeout(300);
      return page;
    };
    const tabA = await openLesson("1.1");
    const tabB = await openLesson("1.1");
    const done = async () =>
      Object.keys((await saved(tabA)).done || {})
        .sort()
        .join(",");
    // Mark a lesson complete (or not), opening it first: completing one moves on to the next lesson.
    const toggleLesson = async (page, lid) => {
      await page.evaluate((lid) => {
        const d = document.querySelector('details.item[data-item="' + lid + '"]');
        for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
      }, lid);
      await press(page, `[data-act="complete"][data-id="${lid}"]`);
      await page.waitForTimeout(300);
    };
    // Type into an exercise's editor the way a learner does; the page saves the draft after 0.5 s.
    const type = async (page, eid, code) => {
      const found = await page.evaluate(
        ([eid, code]) => {
          const ta = document.getElementById("ed-" + eid);
          if (!ta) return false;
          ta.value = code;
          ta.dispatchEvent(new Event("input", { bubbles: true }));
          return true;
        },
        [eid, code],
      );
      check(found, `there is an editor for ${eid}`);
      await page.waitForTimeout(900);
    };
    await toggleLesson(tabB, "1.1");
    await toggleLesson(tabA, "1.2");
    check(
      (await done()) === "1.1,1.2",
      `two tabs: a lesson marked in one survives a save in the other (${await done()})`,
    );
    check(
      await tabA.isVisible('details.item[data-item="1.1"] [data-act="complete"]:text("Mark as not done")'),
      "two tabs: the other tab shows the change",
    );
    await toggleLesson(tabB, "1.1");
    await toggleLesson(tabA, "1.2");
    check(
      (await done()) === "",
      `two tabs: unmarking in one tab isn't undone by the other (${await done()})`,
    );
    // The first two exercise editors in lessons 1.1 and 1.2 (their ids differ between the courses).
    for (const page of [tabA, tabB])
      await page.evaluate(() => {
        for (const lid of ["1.1", "1.2"]) {
          const d = document.querySelector('details.item[data-item="' + lid + '"]');
          for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
        }
      });
    await tabA.waitForTimeout(500);
    const editors = await tabA.evaluate(() =>
      [
        ...document.querySelectorAll(
          'details.item[data-item="1.1"] textarea[data-code], details.item[data-item="1.2"] textarea[data-code]',
        ),
      ].map((t) => t.dataset.code),
    );
    await type(tabB, editors[0], "// from tab B");
    await type(tabA, editors[1], "// from tab A");
    const drafts = await tabA.evaluate(
      (k) =>
        Object.keys(JSON.parse(localStorage.getItem(k) || "{}"))
          .sort()
          .join(","),
      codeKey,
    );
    check(
      drafts === editors.slice(0, 2).sort().join(","),
      `two tabs: code drafts saved in each tab are both kept (${drafts})`,
    );
    await ctx.close();
  } finally {
    await browser.close();
    spawnSync("python3", ["start.py", "--stop"], { cwd: folder, stdio: "ignore" });
    server.kill();
    fs.rmSync(work, { recursive: true, force: true });
  }
  console.log(problems.length ? `\n${problems.length} PROBLEMS` : "\nALL GOOD");
  process.exit(problems.length ? 1 : 0);
})();
