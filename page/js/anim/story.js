/* Story animations: a lesson's animation written as data instead of a render function.
   ANIM.story(id, {title, actors, steps, tryit?})
   actors: {name: {k, x, y, ...}} where k is one of
     code  {lines:[html], size?, w?}         the program, with the current line lit (state: hi)
     val   {html, w?, h?, cls?}              a value in a box
     name  {html, cls?}                      a variable's label ("b" makes it blue)
     text  {html, size?, cls?}               free text (an-eq style)
     hd    {html}                            a heading with optional <small>
     out   {html}                            the output panel ("Output" label added)
     box   {html, w?, cls?}                  a rounded box (an-box2), cls "lo" or "dim"
     chip  {html, cls?}                      a pill (an-chip)
     token {html}                            a round blue token
     card  {html}                            a wide card for a summary line
     stamp {html}                            a red stamp (errors)
     err   {html}                            an error message box
     lbl   {html}                            a small caps label
     arrow {x, y, x2, y2, cls?}              an arrow; cls "lo" or "bad"
     row   {cells:[html], hot?}              a row of cells (list, string, array); hot lights cells
     idx   {labels:[...]}                    index numbers to put under a row
   steps: [{c: caption, d?: seconds (4), ch?: chapter label,
            q?: [question, [options], index of the answer, why],
            s: {name: {x, y, x2, y2, o, sc, html, hi, cls, w, cells, hot}}}]
   Everything starts hidden (o 0); a step's s changes only what it names. Numbers glide over the
   first 0.8 s of a step; text, classes and the lit line change at once. A question pauses the
   animation at the very start of its step, before the step shows the answer. */
function STORY(st) {
  var steps = st.steps,
    starts = [],
    t = 0.6,
    i;
  for (i = 0; i < steps.length; i++) {
    starts.push(t);
    t += steps[i].d || 4;
  }
  var dur = Math.round((t + 1.2) * 10) / 10;
  var names = Object.keys(st.actors);
  /* the full state of every actor after each step */
  var states = [],
    cur = {};
  names.forEach(function (n) {
    var a = st.actors[n],
      o = { o: 0, x: a.x || 0, y: a.y || 0, sc: 1 };
    ["x2", "y2", "html", "hi", "cls", "w", "cells", "hot"].forEach(function (k) {
      if (a[k] != null) o[k] = a[k];
    });
    if (a.k === "code" && o.hi == null) o.hi = -1;
    cur[n] = o;
  });
  var base = JSON.parse(JSON.stringify(cur));
  steps.forEach(function (s) {
    var nx = JSON.parse(JSON.stringify(cur));
    for (var n in s.s || {}) {
      if (!nx[n]) throw new Error("story " + st.title + ": no actor " + n);
      for (var k in s.s[n]) nx[n][k] = s.s[n][k];
    }
    states.push(nx);
    cur = nx;
  });
  var caps = [[0, st.intro || "Press play, or step through it"]],
    chaps = [],
    checks = [];
  steps.forEach(function (s, k) {
    caps.push([starts[k] + 0.05, s.c]);
    if (s.ch) chaps.push([starts[k], s.ch]);
    if (s.q) checks.push({ t: starts[k] + 0.02, q: s.q[0], opts: s.q[1], a: s.q[2], why: s.q[3] });
  });
  if (!chaps.length) chaps.push([0, "Start"]);
  return {
    title: st.title,
    dur: dur,
    caps: caps,
    chaps: chaps,
    checks: checks,
    tryit: st.tryit,
    build: function (stage, H) {
      var els = {};
      names.forEach(function (n) {
        var a = st.actors[n],
          e;
        switch (a.k) {
          case "code":
            e = H.el(
              "an-code",
              a.lines
                .map(function (l) {
                  return "<div>" + l + "</div>";
                })
                .join(""),
            );
            if (a.size) {
              e.style.fontSize = a.size + "px";
              e.style.lineHeight = Math.round(a.size * 1.55) + "px";
            }
            if (a.w) e.style.width = a.w + "px";
            break;
          case "val":
            e = H.el("an-val " + (a.cls || ""), a.html);
            e.style.width = (a.w || 150) + "px";
            e.style.height = (a.h || 90) + "px";
            break;
          case "name":
            e = H.el("an-name " + (a.cls || ""), a.html);
            break;
          case "text":
            e = H.el("an-eq " + (a.cls || ""), a.html);
            if (a.size) e.style.fontSize = a.size + "px";
            if (a.w) {
              e.style.width = a.w + "px";
              e.style.whiteSpace = "normal";
            }
            break;
          case "hd":
            e = H.el("an-hd", a.html);
            break;
          case "out":
            e = H.el("an-out", "");
            break;
          case "box":
            e = H.el("an-box2 " + (a.cls || ""), a.html);
            if (a.w) {
              e.style.width = a.w + "px";
              e.style.whiteSpace = "normal";
            }
            break;
          case "chip":
            e = H.el("an-chip " + (a.cls || ""), a.html);
            break;
          case "token":
            e = H.el("an-token", a.html);
            break;
          case "card":
            e = H.el("an-card", a.html);
            if (a.w) e.style.width = a.w + "px";
            break;
          case "stamp":
            e = H.el("an-stamp", a.html);
            break;
          case "err":
            e = H.el("an-err-box", a.html);
            if (a.w) e.style.width = a.w + "px";
            break;
          case "lbl":
            e = H.el("an-lbl", a.html);
            break;
          case "arrow":
            e = H.el("an-line " + (a.cls || ""));
            break;
          case "row":
            e = H.el("an-lrow");
            break;
          case "idx":
            e = H.el(
              "an-idx",
              (a.labels || [])
                .map(function (l) {
                  return "<span>" + l + "</span>";
                })
                .join(""),
            );
            break;
          default:
            throw new Error("story: unknown actor kind " + a.k);
        }
        if (a.w && (a.k === "out" || a.k === "lbl" || a.k === "chip")) {
          e.style.width = a.w + "px";
          e.style.whiteSpace = "normal";
        }
        e._k = a.k;
        e._shown = {};
        els[n] = e;
      });
      function apply(n, a, b, p) {
        var e = els[n],
          k = e._k,
          L = function (f) {
            return H.lerp(a[f] == null ? b[f] : a[f], b[f], p);
          };
        var pick = p >= 0.5 ? b : a;
        if (k === "arrow") {
          H.line(e, L("x"), L("y"), L("x2"), L("y2"), L("o"));
        } else H.put(e, L("x"), L("y"), L("o"), L("sc"));
        if (pick.html != null && e._shown.html !== pick.html && k !== "code" && k !== "row") {
          e._shown.html = pick.html;
          e.innerHTML = k === "out" ? "<span>Output</span>" + pick.html : pick.html;
        }
        if (k === "code" && e._shown.hi !== b.hi) {
          e._shown.hi = b.hi;
          [].forEach.call(e.children, function (d, m) {
            d.classList.toggle("an-on", m === b.hi);
          });
        }
        if (k === "row") {
          var key = JSON.stringify([pick.cells, pick.hot]);
          if (e._shown.row !== key) {
            e._shown.row = key;
            e.innerHTML = (pick.cells || [])
              .map(function (c, m) {
                var hot =
                  pick.hot != null && (pick.hot === m || (pick.hot.indexOf && pick.hot.indexOf(m) >= 0));
                return "<span" + (hot ? ' style="background:var(--an-hl)"' : "") + ">" + c + "</span>";
              })
              .join("");
          }
        }
        if (pick.cls != null && e._shown.cls !== pick.cls && k !== "code") {
          var bc = {
            val: "an-val",
            name: "an-name",
            box: "an-box2",
            chip: "an-chip",
            arrow: "an-line",
            text: "an-eq",
          }[k];
          if (bc) {
            e._shown.cls = pick.cls;
            e.className = "an-a " + bc + " " + pick.cls;
          }
        }
        if (pick.w != null && k !== "code" && e._shown.w !== pick.w) {
          e._shown.w = pick.w;
          e.style.width = pick.w + "px";
        }
      }
      return function (t) {
        var k = -1;
        for (var m = 0; m < starts.length; m++) if (t >= starts[m]) k = m;
        var prev = k <= 0 ? base : states[k - 1],
          now = k < 0 ? base : states[k];
        var p = k < 0 ? 1 : H.prog(t, starts[k], starts[k] + 0.8);
        names.forEach(function (n) {
          apply(n, prev[n], now[n], p);
        });
      };
    },
  };
}
ANIM.story = function (id, st) {
  ANIM.def(id, STORY(st));
};

/* Two shorthands built on ANIM.story.
   ANIM.flow(id, title, steps): one card per step, stacked down the stage (up to 5).
     step = {ch?, c: caption, t: card label, b: card text (html), q?, lo?: true for the accent colour}
   ANIM.codeflow(id, title, lines, steps): the code on top; each step can light a line, add a note card
     (up to 3) and set the output.
     step = {ch?, c, hi?: line, t?: note label, b?: note text, out?: output html, q?} */
ANIM.flow = function (id, title, steps) {
  var actors = {},
    ss = [],
    gap = steps.length > 4 ? 130 : 150;
  steps.forEach(function (s, i) {
    actors["k" + i] = {
      k: "box",
      x: 40,
      y: 30 + i * gap + 20,
      w: 720,
      cls: "pr" + (s.lo ? " lo" : ""),
      html: "<small>" + (s.t || "") + "</small>" + s.b,
    };
    var st = {};
    st["k" + i] = { o: 1, y: 30 + i * gap };
    if (i > 0) st["k" + (i - 1)] = { cls: "pr dim2" + (steps[i - 1].lo ? " lo" : "") };
    ss.push({ ch: s.ch, c: s.c, q: s.q, d: s.d, s: st });
  });
  ss.push({
    c: steps[steps.length - 1].end || "That's the whole picture",
    d: 3,
    s: (function () {
      var o = {};
      steps.forEach(function (s, i) {
        o["k" + i] = { cls: "pr" + (s.lo ? " lo" : "") };
      });
      return o;
    })(),
  });
  ANIM.story(id, { title: title, actors: actors, steps: ss });
};
ANIM.codeflow = function (id, title, lines, steps, opt) {
  opt = opt || {};
  var size = opt.size || (lines.length > 6 ? 20 : lines.length > 5 ? 22 : 24);
  var longest = Math.max.apply(
    null,
    lines.map(function (l) {
      return l.replace(/<[^>]*>/g, "").replace(/&[a-z]+;/g, "x").length;
    }),
  );
  size = Math.max(
    16,
    Math.min(size, Math.floor(676 / (longest * 0.61))),
  ); /* fit the longest line in the panel */
  var top = 30 + Math.round(size * 1.55) * lines.length + 60;
  var actors = {
    code: { k: "code", x: 40, y: 30, lines: lines, size: size },
    out: { k: "out", x: 50, y: 650, w: 700, html: "" },
  };
  var n = 0,
    ss = [],
    gap = Math.min(110, Math.floor((620 - top) / 3));
  steps.forEach(function (s, i) {
    var st = { code: { o: 1 } };
    if (s.hi != null) st.code.hi = s.hi;
    if (s.b) {
      var k = "n" + n;
      actors[k] = {
        k: "box",
        x: 40,
        y: top + (n % 3) * gap + 16,
        w: 720,
        cls: "pr",
        html: "<small>" + (s.t || "") + "</small>" + s.b,
      };
      st[k] = { o: 1, y: top + (n % 3) * gap };
      if (n >= 3) st["n" + (n - 3)] = { o: 0 };
      n++;
    }
    if (s.out != null) st.out = { o: 1, html: s.out };
    ss.push({ ch: s.ch, c: s.c, q: s.q, d: s.d, s: st });
  });
  ANIM.story(id, { title: title, actors: actors, steps: ss });
};
