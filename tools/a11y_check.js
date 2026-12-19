// Accessibility check: runs axe (axe-core) on the course's main views in a real browser and fails on
// serious or critical problems. Runs on a copy of the course in a temporary folder.
//   usage: node tools/a11y_check.js PORT LESSON      (from the repository folder)
const { chromium } = require("playwright");
const { AxeBuilder } = require("@axe-core/playwright");
const { spawn, spawnSync } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
const fs = require("fs");
const os = require("os");
const path = require("path");

const port = Number(process.argv[2]);
const lid = process.argv[3];
if (!port || !lid) {
  console.error("usage: node tools/a11y_check.js PORT LESSON");
  process.exit(2);
}
const VIEWS = ["map", "today", "curriculum", "review", "progress", "grades", "options"];
const SERIOUS = new Set(["serious", "critical"]);

(async () => {
  await refuseBusyPort(port);
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "a11y-check-"));
  const copied = spawnSync("sh", ["-c", 'git ls-files -z | xargs -0 cp --parents -t "$0"', work], {
    stdio: "inherit",
  });
  if (copied.status !== 0) throw new Error("couldn't copy the course to " + work);
  const server = spawn("python3", ["start.py", "--no-browser"], { cwd: work, stdio: "ignore" });
  const browser = await chromium.launch();
  const found = [];
  try {
    await new Promise((r) => setTimeout(r, 2500));
    const context = await browser.newContext({ viewport: { width: 1100, height: 900 } });
    const page = await context.newPage();
    for (const view of VIEWS) {
      await page.goto(`http://127.0.0.1:${port}/#${view}`);
      await page.waitForTimeout(1500);
      if (view === "curriculum") {
        // One lesson open, with its exercises, examples and quick checks.
        await page.evaluate((lid) => {
          const d = document.querySelector('details.item[data-item="' + lid + '"]');
          for (let x = d; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
        }, lid);
        await page.waitForTimeout(800);
      }
      const result = await new AxeBuilder({ page }).analyze();
      for (const v of result.violations) {
        found.push({
          view,
          impact: v.impact,
          id: v.id,
          help: v.help,
          nodes: v.nodes.length,
          target: v.nodes[0].target.join(" "),
        });
      }
    }
    // The two overlays opened from the top bar.
    for (const act of ["display", "search"]) {
      await page.goto(`http://127.0.0.1:${port}/#today`);
      await page.waitForTimeout(1200);
      await page.click(`[data-act="${act}"]`);
      await page.waitForTimeout(500);
      const result = await new AxeBuilder({ page }).analyze();
      for (const v of result.violations) {
        found.push({
          view: act + " open",
          impact: v.impact,
          id: v.id,
          help: v.help,
          nodes: v.nodes.length,
          target: v.nodes[0].target.join(" "),
        });
      }
    }
  } finally {
    await browser.close();
    spawnSync("python3", ["start.py", "--stop"], { cwd: work, stdio: "ignore" });
    server.kill();
    fs.rmSync(work, { recursive: true, force: true });
  }
  for (const f of found)
    console.log(
      `${SERIOUS.has(f.impact) ? "FAIL" : "note"}  ${f.view}: ${f.impact} ${f.id} (${f.nodes}x) ${f.help}  e.g. ${f.target}`,
    );
  const serious = found.filter((f) => SERIOUS.has(f.impact));
  console.log(
    serious.length ? `\n${serious.length} SERIOUS PROBLEMS` : "\nALL GOOD (no serious or critical problems)",
  );
  process.exit(serious.length ? 1 : 0);
})();
