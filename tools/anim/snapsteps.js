// usage: node snapsteps.js file.html lid1,lid2,... outdir [width] [scheme]  -> one PNG per caption step of each animation
/* global ANIM -- the page's animation registry, used inside page.evaluate() */
const { chromium } = require("playwright");
(async () => {
  const [file, lids, outdir, w, scheme] = process.argv.slice(2);
  const b = await chromium.launch();
  const pg = await b.newPage({
    viewport: { width: +(w || 900), height: 1100 },
    colorScheme: scheme || "light",
  });
  const errs = [];
  pg.on("pageerror", (e) => errs.push(e.message));
  await pg.goto("file://" + file + "#curriculum");
  await pg.waitForTimeout(1500);
  await pg.evaluate(() => {
    const t = document.querySelector('[data-act="track"][data-v="F"]');
    if (t) t.click();
  });
  await pg.waitForTimeout(300);
  for (const lid of lids.split(",")) {
    const ok = await pg.evaluate((lid) => {
      let d = document.querySelector('details.item[data-item="' + lid + '"]');
      if (!d) {
        for (const v of ["F", "A", "P"]) {
          const t = document.querySelector('[data-act="track"][data-v="' + v + '"]');
          if (t) t.click();
          d = document.querySelector('details.item[data-item="' + lid + '"]');
          if (d) break;
        }
      }
      if (!d) return "no item";
      let x = d.parentElement;
      while (x) {
        if (x.tagName === "DETAILS") x.open = true;
        x = x.parentElement;
      }
      if (!d.open) d.querySelector("summary").click();
      return "ok";
    }, lid);
    await pg.waitForTimeout(700);
    const wrap = await pg.$('details.item[data-item="' + lid + '"] details.an-wrap');
    if (!wrap) {
      console.log(lid, "NO WRAP", ok);
      continue;
    }
    await wrap.evaluate((d) => {
      d.open = true;
    });
    await pg.waitForTimeout(400);
    const host = await pg.$('details.item[data-item="' + lid + '"] .anim');
    const caps = await pg.evaluate((id) => ANIM.get(id).caps.map((c) => c[0]), lid);
    const box = await pg.$('details.item[data-item="' + lid + '"] .anim');
    let n = 0;
    for (const t of caps.slice(1)) {
      await host.evaluate((h, t) => h.anSeek(t), t + 0.9);
      await pg.waitForTimeout(50);
      await box.screenshot({ path: `${outdir}/${lid}_${String(n++).padStart(2, "0")}.png` });
    }
    console.log(lid, "steps", n);
  }
  console.log("errors", errs);
  await b.close();
})();
