// usage: node checkanim.js file.html lid1,lid2,...|ALL  -> reports actors that leave the stage or overlap, per step
/* global ANIM -- the page's animation registry, used inside page.evaluate() */
const { chromium } = require("playwright");
(async () => {
  const [file, lids] = process.argv.slice(2);
  const b = await chromium.launch();
  const pg = await b.newPage({ viewport: { width: 900, height: 1100 } });
  const errs = [];
  pg.on("pageerror", (e) => errs.push(e.message));
  await pg.goto("file://" + file + "#curriculum");
  await pg.waitForTimeout(1500);
  await pg.evaluate(() => {
    const t = document.querySelector('[data-act="track"][data-v="F"]');
    if (t) t.click();
  });
  await pg.waitForTimeout(300);
  const list =
    lids === "ALL"
      ? await pg.evaluate(() =>
          [...document.querySelectorAll("details.item[data-item]")].map((d) => d.dataset.item),
        )
      : lids.split(",");
  let bad = 0,
    n = 0;
  for (const lid of list) {
    const has = await pg.evaluate((lid) => {
      let d = document.querySelector('details.item[data-item="' + lid + '"]');
      if (!d) {
        for (const v of ["F", "A", "P"]) {
          const t = document.querySelector('[data-act="track"][data-v="' + v + '"]');
          if (t) t.click();
          d = document.querySelector('details.item[data-item="' + lid + '"]');
          if (d) break;
        }
      }
      if (!d) return false;
      let x = d.parentElement;
      while (x) {
        if (x.tagName === "DETAILS") x.open = true;
        x = x.parentElement;
      }
      if (!d.open) d.querySelector("summary").click();
      return true;
    }, lid);
    if (!has) continue;
    await pg.waitForTimeout(500);
    const ok = await pg.evaluate((lid) => {
      const w = document.querySelector('details.item[data-item="' + lid + '"] details.an-wrap');
      if (!w) return false;
      w.open = true;
      return true;
    }, lid);
    if (!ok) {
      continue;
    }
    n++;
    await pg.waitForTimeout(300);
    const rep = await pg.evaluate((lid) => {
      const host = document.querySelector('details.item[data-item="' + lid + '"] .anim');
      const sp = ANIM.get(lid);
      const st = host.querySelector(".an-stage");
      const out = [];
      const caps = sp.caps.map((c) => c[0]).slice(1);
      caps.forEach((t, k) => {
        host.anSeek(t + 0.95);
        const sr = st.getBoundingClientRect();
        const sc = sr.width / 800;
        const els = [...st.querySelectorAll(".an-a")].filter(
          (e) =>
            !e.classList.contains("an-line") &&
            parseFloat(e.style.opacity || "1") > 0.5 &&
            e.style.visibility !== "hidden" &&
            e.parentElement === st,
        );
        const R = els.map((e) => {
          const r = e.getBoundingClientRect();
          return {
            e,
            l: (r.left - sr.left) / sc,
            t: (r.top - sr.top) / sc,
            r: (r.right - sr.left) / sc,
            b: (r.bottom - sr.top) / sc,
            txt: (e.textContent || e.className).slice(0, 28),
          };
        });
        els.forEach((e) => {
          if (e.scrollWidth > e.clientWidth + 3)
            out.push(
              `step ${k + 1}: text wider than its box: "${(e.textContent || "").slice(0, 28)}" (${e.scrollWidth} > ${e.clientWidth})`,
            );
        });
        R.forEach((a) => {
          if (a.l < -2 || a.t < -2 || a.r > 802 || a.b > 722)
            out.push(
              `step ${k + 1}: off stage: "${a.txt}" [${Math.round(a.l)},${Math.round(a.t)},${Math.round(a.r)},${Math.round(a.b)}]`,
            );
        });
        for (let i = 0; i < R.length; i++)
          for (let j = i + 1; j < R.length; j++) {
            const a = R[i],
              c = R[j];
            const w = Math.min(a.r, c.r) - Math.max(a.l, c.l),
              h = Math.min(a.b, c.b) - Math.max(a.t, c.t);
            if (w > 6 && h > 6) {
              const ar = Math.min((a.r - a.l) * (a.b - a.t), (c.r - c.l) * (c.b - c.t));
              if (w * h > 0.08 * ar) out.push(`step ${k + 1}: overlap "${a.txt}" / "${c.txt}"`);
            }
          }
      });
      return [...new Set(out)];
    }, lid);
    if (rep.length) {
      bad++;
      console.log(lid + ":\n  " + rep.join("\n  "));
    }
  }
  console.log(
    `${n} animations checked, ${bad} with layout problems; page errors: ${errs.length ? errs.join(" | ") : "none"}`,
  );
  await b.close();
})();
