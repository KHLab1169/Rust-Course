// Browser smoke test: start the app, open lessons with animations, play each briefly, and fail
// on any page error.  usage: node tools/smoke.js PORT lesson,lesson,...   (from the repo folder)
// BROWSER=firefox or BROWSER=webkit (Safari's engine) runs it in that browser instead of Chromium.
const playwright = require("playwright");
const engine = process.env.BROWSER || "chromium";
if (!["chromium", "firefox", "webkit"].includes(engine))
  throw new Error("BROWSER must be chromium, firefox or webkit");
const { spawn } = require("child_process");
const { refuseBusyPort } = require("./port_guard");
(async () => {
  const [port, list] = process.argv.slice(2);
  await refuseBusyPort(port);
  const srv = spawn("python3", ["start.py", "--no-browser"], { stdio: "ignore" });
  const errs = [];
  try {
    await new Promise((r) => setTimeout(r, 2500));
    const b = await playwright[engine].launch();
    const pg = await b.newPage({ viewport: { width: 1100, height: 900 } });
    pg.on("pageerror", (e) => errs.push(e.message));
    await pg.goto(`http://127.0.0.1:${port}/#curriculum`);
    await pg.waitForTimeout(2500);
    await pg.evaluate(() => {
      const t = document.querySelector('[data-act="track"][data-v="F"]');
      if (t) t.click();
    });
    for (const lid of list.split(",")) {
      await pg.evaluate((lid) => {
        const d = document.querySelector('details.item[data-item="' + lid + '"]');
        let x = d.parentElement;
        while (x) {
          if (x.tagName === "DETAILS") x.open = true;
          x = x.parentElement;
        }
        if (!d.open) d.querySelector("summary").click();
      }, lid);
      await pg.waitForTimeout(600);
      const closed = await pg.evaluate((lid) => {
        const w = document.querySelector('details.item[data-item="' + lid + '"] details.an-wrap');
        if (!w) return null;
        const was = !w.open && !w.querySelector(".anim[data-on]");
        w.open = true;
        return was;
      }, lid);
      if (closed === false) errs.push(`animation in ${lid} was not collapsed`);
      await pg.waitForTimeout(400);
      const ok = await pg.evaluate((lid) => {
        const h = document.querySelector('details.item[data-item="' + lid + '"] .anim');
        if (!h || !h.anSeek) return false;
        h.querySelector(".an-play").click();
        return true;
      }, lid);
      await pg.waitForTimeout(1200);
      const t = await pg.evaluate((lid) => {
        const h = document.querySelector('details.item[data-item="' + lid + '"] .anim');
        return h ? Number(h.querySelector(".an-scrub").value) : -1;
      }, lid);
      console.log(lid, ok ? `animation mounted, played to ${t.toFixed(1)} s` : "NO ANIMATION");
      if (!ok || !(t > 0)) errs.push(`animation in ${lid} did not play`);
    }
    await b.close();
  } finally {
    srv.kill();
  }
  if (errs.length) {
    console.log("PROBLEMS\n - " + errs.join("\n - "));
    process.exit(1);
  }
  console.log("ALL GOOD");
})();
