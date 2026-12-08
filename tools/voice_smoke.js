// Listen with the natural voice: open a lesson, press Listen, and check that paragraphs are read
// (the bar moves on) with real, non-silent audio and no errors.
//   node tools/voice_smoke.js http://127.0.0.1:PORT/index.html LESSON
const { chromium } = require("playwright");

(async () => {
  const [url, lesson] = process.argv.slice(2);
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const problems = [];
  page.on("pageerror", (e) => problems.push("page error: " + e));
  // Measure the loudness of each audio file the page plays, to tell speech from silence.
  await page.addInitScript(() => {
    window.__levels = [];
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      if (this.src.startsWith("blob:"))
        fetch(this.src)
          .then((r) => r.arrayBuffer())
          .then((b) => {
            const s = new Int16Array(b.slice(44));
            let peak = 0;
            for (let i = 0; i < s.length; i++) peak = Math.max(peak, Math.abs(s[i]));
            window.__levels.push({ seconds: s.length / 22050, peak });
          });
      return play.call(this);
    };
  });
  await page.goto(url + "#curriculum");
  await page.waitForTimeout(1500);
  await page.evaluate((lid) => {
    const d = document.querySelector('details.item[data-item="' + lid + '"]');
    for (let x = d.parentElement; x; x = x.parentElement) if (x.tagName === "DETAILS") x.open = true;
    d.querySelector("summary").click();
  }, lesson);
  await page.waitForTimeout(800);
  await page.locator('details.item[data-item="' + lesson + '"] .ls-btn').click();
  let reached = "";
  for (let t = 0; t < 120 && !/Reading 3 of/.test(reached); t++) {
    await page.waitForTimeout(500);
    reached = await page.evaluate(() => (document.querySelector("#lsbar .lsn") || {}).textContent || "");
  }
  const warning = await page.evaluate(() => {
    const w = document.querySelector("#lsbar .lsw");
    return w && !w.hidden ? w.textContent : "";
  });
  const levels = await page.evaluate(() => window.__levels);
  await browser.close();
  console.log("bar:", reached || "(nothing)", "| audio files:", JSON.stringify(levels));
  if (warning) problems.push("warning in the Listen bar: " + warning);
  if (!/Reading 3 of/.test(reached)) problems.push("the voice did not get past the second paragraph");
  if (!levels.length || !levels.every((l) => l.seconds > 0.3 && l.peak > 1000))
    problems.push("audio missing or silent");
  if (problems.length) {
    console.log("VOICE PROBLEMS:\n  " + problems.join("\n  "));
    process.exit(1);
  }
  console.log("VOICE OK");
})();
