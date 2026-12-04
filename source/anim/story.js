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
  var steps = st.steps, starts = [], t = 0.6, i;
  for (i = 0; i < steps.length; i++) { starts.push(t); t += steps[i].d || 4; }
  var dur = Math.round((t + 1.2) * 10) / 10;
  var names = Object.keys(st.actors);
  /* the full state of every actor after each step */
  var states = [], cur = {};
  names.forEach(function (n) {
    var a = st.actors[n], o = { o: 0, x: a.x || 0, y: a.y || 0, sc: 1 };
    ["x2", "y2", "html", "hi", "cls", "w", "cells", "hot"].forEach(function (k) { if (a[k] != null) o[k] = a[k]; });
    if (a.k === "code" && o.hi == null) o.hi = -1;
    cur[n] = o;
  });
  var base = JSON.parse(JSON.stringify(cur));
  steps.forEach(function (s) {
    var nx = JSON.parse(JSON.stringify(cur));
    for (var n in (s.s || {})) {
      if (!nx[n]) throw new Error("story " + st.title + ": no actor " + n);
      for (var k in s.s[n]) nx[n][k] = s.s[n][k];
    }
    states.push(nx); cur = nx;
  });
  var caps = [[0, st.intro || "Press play, or step through it"]], chaps = [], checks = [];
  steps.forEach(function (s, k) {
    caps.push([starts[k] + 0.05, s.c]);
    if (s.ch) chaps.push([starts[k], s.ch]);
    if (s.q) checks.push({ t: starts[k] + 0.02, q: s.q[0], opts: s.q[1], a: s.q[2], why: s.q[3] });
  });
  if (!chaps.length) chaps.push([0, "Start"]);
  return {
    title: st.title, dur: dur, caps: caps, chaps: chaps, checks: checks, tryit: st.tryit,
    build: function (stage, H) {
      var els = {};
      names.forEach(function (n) {
        var a = st.actors[n], e;
        switch (a.k) {
          case "code":
            e = H.el("an-code", a.lines.map(function (l) { return "<div>" + l + "</div>"; }).join(""));
            if (a.size) { e.style.fontSize = a.size + "px"; e.style.lineHeight = Math.round(a.size * 1.55) + "px"; }
            if (a.w) e.style.width = a.w + "px";
            break;
          case "val": e = H.el("an-val " + (a.cls || ""), a.html); e.style.width = (a.w || 150) + "px"; e.style.height = (a.h || 90) + "px"; break;
          case "name": e = H.el("an-name " + (a.cls || ""), a.html); break;
          case "text": e = H.el("an-eq " + (a.cls || ""), a.html); if (a.size) e.style.fontSize = a.size + "px"; if (a.w) { e.style.width = a.w + "px"; e.style.whiteSpace = "normal"; } break;
          case "hd": e = H.el("an-hd", a.html); break;
          case "out": e = H.el("an-out", ""); break;
          case "box": e = H.el("an-box2 " + (a.cls || ""), a.html); if (a.w) { e.style.width = a.w + "px"; e.style.whiteSpace = "normal"; } break;
          case "chip": e = H.el("an-chip " + (a.cls || ""), a.html); break;
          case "token": e = H.el("an-token", a.html); break;
          case "card": e = H.el("an-card", a.html); if (a.w) e.style.width = a.w + "px"; break;
          case "stamp": e = H.el("an-stamp", a.html); break;
          case "err": e = H.el("an-err-box", a.html); if (a.w) e.style.width = a.w + "px"; break;
          case "lbl": e = H.el("an-lbl", a.html); break;
          case "arrow": e = H.el("an-line " + (a.cls || "")); break;
          case "row": e = H.el("an-lrow"); break;
          case "idx": e = H.el("an-idx", (a.labels || []).map(function (l) { return "<span>" + l + "</span>"; }).join("")); break;
          default: throw new Error("story: unknown actor kind " + a.k);
        }
        if (a.w && (a.k === "out" || a.k === "lbl" || a.k === "chip")) { e.style.width = a.w + "px"; e.style.whiteSpace = "normal"; }
        e._k = a.k; e._shown = {}; els[n] = e;
      });
      function apply(n, a, b, p) {
        var e = els[n], k = e._k, L = function (f) { return H.lerp(a[f] == null ? b[f] : a[f], b[f], p); };
        var pick = p >= 0.5 ? b : a;
        if (k === "arrow") { H.line(e, L("x"), L("y"), L("x2"), L("y2"), L("o")); }
        else H.put(e, L("x"), L("y"), L("o"), L("sc"));
        if (pick.html != null && e._shown.html !== pick.html && k !== "code" && k !== "row") {
          e._shown.html = pick.html;
          e.innerHTML = k === "out" ? "<span>Output</span>" + pick.html : pick.html;
        }
        if (k === "code" && e._shown.hi !== b.hi) { e._shown.hi = b.hi; [].forEach.call(e.children, function (d, m) { d.classList.toggle("an-on", m === b.hi); }); }
        if (k === "row") {
          var key = JSON.stringify([pick.cells, pick.hot]);
          if (e._shown.row !== key) {
            e._shown.row = key;
            e.innerHTML = (pick.cells || []).map(function (c, m) {
              var hot = pick.hot != null && (pick.hot === m || (pick.hot.indexOf && pick.hot.indexOf(m) >= 0));
              return "<span" + (hot ? " style=\"background:var(--an-hl)\"" : "") + ">" + c + "</span>";
            }).join("");
          }
        }
        if (pick.cls != null && e._shown.cls !== pick.cls && k !== "code") {
          var bc = { val: "an-val", name: "an-name", box: "an-box2", chip: "an-chip", arrow: "an-line", text: "an-eq" }[k];
          if (bc) { e._shown.cls = pick.cls; e.className = "an-a " + bc + " " + pick.cls; }
        }
        if (pick.w != null && k !== "code" && e._shown.w !== pick.w) { e._shown.w = pick.w; e.style.width = pick.w + "px"; }
      }
      return function (t) {
        var k = -1;
        for (var m = 0; m < starts.length; m++) if (t >= starts[m]) k = m;
        var prev = k <= 0 ? base : states[k - 1], now = k < 0 ? base : states[k];
        var p = k < 0 ? 1 : H.prog(t, starts[k], starts[k] + 0.8);
        names.forEach(function (n) { apply(n, prev[n], now[n], p); });
      };
    }
  };
}
ANIM.story = function (id, st) { ANIM.def(id, STORY(st)); };
