// Browser check of renumbered exercises: progress saved under an exercise's old number must show up
// under its new one (RENUMBERED in page/js/app/core.js). Opens index.html as a file, in a fresh browser
// profile, so it needs no server and never touches your own progress.
//   usage: node tools/renumber_check.js         (from the repository folder)
const { chromium } = require("playwright");
const fs = require("fs");
const path = require("path");

const OLD = "1.1c";
const NEW = "1.2d";
const CSS_NEW = NEW.replace(".", "\\.");
const DAY = "2026-12-01";
const problems = [];
function check(ok, what) {
  console.log((ok ? "ok    " : "FAIL  ") + what);
  if (!ok) problems.push(what);
}

(async () => {
  const browser = await chromium.launch();
  try {
    const open = async (state, code, review) => {
      const page = await (await browser.newContext()).newPage();
      await page.addInitScript(
        ([state, code, review]) => {
          localStorage.setItem("rscc.v1", JSON.stringify(state));
          localStorage.setItem("rscc.code", JSON.stringify(code));
          localStorage.setItem("rscc.review", JSON.stringify(review));
        },
        [state, code, review],
      );
      await page.goto("file://" + path.resolve("index.html") + "#curriculum");
      await page.waitForTimeout(800);
      await page.evaluate(() => {
        for (const lid of ["1.1", "1.2", "3.2", "8.3", "17.4"])
          for (let x = document.querySelector(`details.item[data-item="${lid}"]`); x; x = x.parentElement)
            if (x.tagName === "DETAILS") x.open = true;
      });
      await page.waitForSelector(`#ed-${CSS_NEW}`, { state: "attached", timeout: 5000 });
      return page;
    };
    const stored = (page, key) => page.evaluate((k) => JSON.parse(localStorage.getItem(k)), key);
    const draft = (page) => page.inputValue(`#ed-${CSS_NEW}`);
    // The page writes its progress back to storage on the next change, such as finishing a lesson.
    const savedAfterChange = async (page) => {
      await page.click('[data-act="complete"][data-id="1.1"]');
      await page.waitForTimeout(400);
      return stored(page, "rscc.v1");
    };

    let page = await open(
      {
        ex: { [OLD]: DAY, "1.1a": DAY },
        hint: { [OLD]: 2 },
        auto: { [OLD]: { p: 3, t: 3, at: DAY } },
        alog: [[DAY, OLD, 3, 3, null]],
        ts: 1,
      },
      { [OLD]: "// my review answer" },
      { [OLD]: { lid: "1.1", backup: "// my earlier answer", at: DAY } },
    );
    check((await draft(page)) === "// my review answer", "the code draft shows in the editor");
    const stop = `[data-act="revcancel"][data-id="${NEW}"]`;
    check((await page.locator(stop).count()) === 1, "a review under way goes on");
    await page.click(stop);
    await page.waitForTimeout(400);
    check((await page.locator(stop).count()) === 0, "stopping the review redraws the new lesson");
    check((await draft(page)) === "// my earlier answer", "and brings back the earlier answer");

    const state = await savedAfterChange(page);
    check(state.ex[NEW] === DAY && state.ex["1.1a"] === DAY, "finished exercises are kept");
    check(state.hint[NEW] === 2 && state.auto[NEW].p === 3, "hints and test results are kept");
    check(state.alog[0][1] === NEW, "the attempts list uses the new number");
    const all = JSON.stringify([state, await stored(page, "rscc.code"), await stored(page, "rscc.review")]);
    check(!all.includes(`"${OLD}"`), "nothing is left under the old number");

    // No review under way here: stopping one restarts its schedule, by design.
    page = await open(
      { ex: { [OLD]: DAY, [NEW]: "2026-12-05" }, xr: { [OLD]: { stage: 1, due: DAY } }, ts: 1 },
      { [OLD]: "old", [NEW]: "new" },
      {},
    );
    check((await draft(page)) === "new", "a draft already under the new number wins");
    const newer = await savedAfterChange(page);
    check(newer.ex[NEW] === "2026-12-05", "and so does newer progress");
    check(newer.xr[NEW].stage === 1 && newer.xr[NEW].due === DAY, "the review date is kept");

    // Every renumbered exercise, not only the one above.
    const core = fs.readFileSync("page/js/app/core.js", "utf8");
    const pairs = [...core.match(/^var RENUMBERED = (\{[^}]*\});/m)[1].matchAll(/"([^"]+)": "([^"]+)"/g)];
    const old = (value) => Object.fromEntries(pairs.map(([, from]) => [from, value]));
    page = await open({ ex: old(DAY), ts: 1 }, old("// mine"), {});
    const every = await savedAfterChange(page);
    for (const [, from, to] of pairs) {
      const shown = await page.evaluate((id) => document.getElementById("ed-" + id)?.value, to);
      check(every.ex[to] === DAY && !every.ex[from] && shown === "// mine", `${from} is kept as ${to}`);
    }
  } finally {
    await browser.close();
  }
  console.log(problems.length ? `\n${problems.length} PROBLEMS` : "\nALL GOOD");
  process.exit(problems.length ? 1 : 0);
})();
