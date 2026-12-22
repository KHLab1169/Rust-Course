/* Calm reading: Display menu, Today / Review / Progress views, one lesson at a time. */
(function () {
  var D = window.DISPLAY || { theme: "dark", size: "m", focus: true };
  function saveD() {
    try {
      localStorage.setItem("course-display", JSON.stringify(D));
    } catch (e) {}
  }
  function applyD() {
    var r = document.documentElement;
    if (D.theme === "bright") {
      r.removeAttribute("data-calm");
      r.removeAttribute("data-theme");
    } else {
      r.setAttribute("data-calm", D.theme);
      r.setAttribute("data-theme", D.theme === "sepia" ? "light" : "dark");
    }
    r.setAttribute("data-size", D.size);
  }

  /* ---------- Display menu ---------- */
  function seg(key, opts) {
    return (
      '<div class="seg2" role="group">' +
      opts
        .map(function (o) {
          return (
            '<button type="button" data-dk="' +
            key +
            '" data-dv="' +
            o[0] +
            '" aria-pressed="' +
            (D[key] === o[0]) +
            '">' +
            o[1] +
            "</button>"
          );
        })
        .join("") +
      "</div>"
    );
  }
  function menuHtml() {
    return (
      "<h3>Colours</h3>" +
      seg("theme", [
        ["dark", "Soft dark"],
        ["sepia", "Warm light"],
        ["bright", "Bright"],
      ]) +
      "<h3>Text size</h3>" +
      seg("size", [
        ["s", "Small"],
        ["m", "Medium"],
        ["l", "Large"],
      ]) +
      '<label class="ck"><input type="checkbox" data-dk="focus"' +
      (D.focus ? " checked" : "") +
      '><span>Show one lesson at a time<br><small class="muted">Opening a lesson hides everything else. Esc brings it back.</small></span></label>'
    );
  }
  function closeMenu() {
    var m = document.getElementById("disp");
    if (m) m.remove();
    var b = document.querySelector('[data-act="display"]');
    if (b) b.setAttribute("aria-expanded", "false");
  }
  function openMenu(btn) {
    closeMenu();
    var m = document.createElement("div");
    m.id = "disp";
    m.setAttribute("role", "dialog");
    m.setAttribute("aria-label", "Display settings");
    m.innerHTML = menuHtml();
    document.body.appendChild(m);
    var r = btn.getBoundingClientRect();
    m.style.top = r.bottom + 8 + "px";
    m.style.left =
      Math.max(12, Math.min(window.innerWidth - m.offsetWidth - 12, r.right - m.offsetWidth)) + "px";
    btn.setAttribute("aria-expanded", "true");
    var f = m.querySelector('[aria-pressed="true"]');
    if (f) f.focus();
  }
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest('[data-act="display"]');
    if (b) {
      if (document.getElementById("disp")) closeMenu();
      else openMenu(b);
      return;
    }
    var o = e.target.closest && e.target.closest("#disp [data-dk]");
    if (o && o.tagName === "BUTTON") {
      D[o.dataset.dk] = o.dataset.dv;
      saveD();
      applyD();
      o.parentNode.querySelectorAll("button").forEach(function (x) {
        x.setAttribute("aria-pressed", String(x === o));
      });
      return;
    }
    if (!(e.target.closest && e.target.closest("#disp"))) closeMenu();
  });
  document.addEventListener("change", function (e) {
    if (e.target.matches && e.target.matches('#disp input[data-dk="focus"]')) {
      D.focus = e.target.checked;
      saveD();
      if (!D.focus && typeof FOCUS !== "undefined" && FOCUS) setFocus(null);
    }
  });
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape" && document.getElementById("disp")) {
      closeMenu();
      var b = document.querySelector('[data-act="display"]');
      if (b) b.focus();
    }
  });
  window.addEventListener("resize", closeMenu);

  /* ---------- one lesson at a time ---------- */
  document.addEventListener("click", function (e) {
    var sm = e.target.closest && e.target.closest("details.item > summary");
    if (!sm || !D.focus || typeof setFocus !== "function") return;
    var d = sm.parentNode,
      id = d.dataset.item;
    setTimeout(function () {
      if (d.open && FOCUS !== id) setFocus(id);
      else if (!d.open && FOCUS === id) setFocus(null);
    }, 0);
  });
  if (typeof openItem === "function") {
    var _open = openItem;
    openItem = function (id) {
      _open(id);
      if (D.focus)
        setTimeout(function () {
          setFocus(id);
        }, 120);
    };
  }

  /* ---------- views ---------- */
  var _view = currentView;
  currentView = function () {
    var h = location.hash.replace("#", "");
    return h === "review" || h === "progress" ? h : _view();
  };
  var _dash = viewControl;

  function reviewCounts() {
    var cards = fcDue().length,
      lessons = dueReviews().length,
      exercises = xrDue().length,
      m = mistakesData();
    return {
      cards: cards,
      lessons: lessons,
      exercises: exercises,
      mist: m.exs.length + m.qs.length,
      min: Math.round(cards * 0.6 + lessons * 10 + exercises * 6),
    };
  }

  function nextCard(next) {
    if (!next)
      return '<article class="panel next"><p class="eyebrow">All done</p><h2>You finished your path</h2><p class="learn">Keep your reviews going, or change your study path on the Progress tab to continue.</p></article>';
    return (
      '<article class="panel next"><p class="eyebrow">Up next &middot; ' +
      esc(trackName(next.mod.track)) +
      " &middot; " +
      esc(next.mod.t) +
      "</p><h2>" +
      esc(next.id + " " + next.t) +
      "</h2>" +
      '<p class="learn" style="margin-top:10px">' +
      esc(next.learn) +
      "</p>" +
      '<div class="row" style="margin-top:14px"><button class="btn primary" data-act="open" data-id="' +
      esc(next.id) +
      '">Open lesson</button><span class="muted mono">' +
      fmtMin(next.min) +
      " &middot; " +
      exDone(next) +
      "/" +
      next.ex.length +
      " exercises</span></div></article>"
    );
  }

  viewControl = function () {
    var t = today(),
      next = nextItem(),
      st = stats(),
      streak = calcStreak(),
      rc = reviewCounts();
    var rem = (reminders() || [])[0];
    var remHtml = rem
      ? '<div class="t-rem"><div><b>' +
        esc(rem.h) +
        "</b><br><span>" +
        esc(rem.p) +
        "</span></div>" +
        (rem.a
          ? '<button class="btn small" data-act="' +
            rem.a.act +
            '"' +
            (rem.a.id ? ' data-id="' + esc(rem.a.id) + '"' : "") +
            (rem.a.view ? ' data-view="' + rem.a.view + '"' : "") +
            ">" +
            esc(rem.a.label) +
            "</button>"
          : "") +
        "</div>"
      : "";
    var total = rc.cards + rc.lessons + rc.exercises;
    var revHtml =
      '<section class="panel t-rev">' +
      (total
        ? '<span class="n">' +
          total +
          '</span><p><b>To review today</b><br><span class="muted">' +
          [
            rc.cards ? rc.cards + " flashcard" + (rc.cards === 1 ? "" : "s") : "",
            rc.lessons ? rc.lessons + " lesson" + (rc.lessons === 1 ? "" : "s") + " to rebuild" : "",
            rc.exercises ? rc.exercises + " exercise" + (rc.exercises === 1 ? "" : "s") + " to redo" : "",
          ]
            .filter(Boolean)
            .join(", ")
            .replace(/, ([^,]*)$/, " and $1") +
          ", about " +
          Math.max(1, rc.min) +
          ' min.</span></p><a class="btn primary" href="#review">Start review</a>'
        : '<p><b>Nothing to review today.</b><br><span class="muted">Finished lessons and hard exercises come back here on a schedule, so they stick.</span></p><a class="btn" href="#review">Open Review</a>') +
      "</section>";
    return (
      '<div class="today"><div class="t-head"><p class="eyebrow">' +
      esc(fmtDateLong(t)) +
      "</p><h1>Today</h1>" +
      '<p class="t-line">' +
      st.pct +
      "% of your path &middot; " +
      (streak ? streak + "-day streak" : "no streak yet") +
      ' &middot; <a href="#progress">See progress</a></p></div>' +
      remHtml +
      nextCard(next) +
      challengeCard(next) +
      revHtml +
      "</div>"
    );
  };

  /* Weekly chapter challenge: the latest unfinished challenge of a chapter whose lessons are all done. */
  function challenges() {
    var out = [];
    TRACK1_MODULES.forEach(function (m, mi) {
      m.items.forEach(function (it) {
        it.ex.forEach(function (e) {
          if (/x$/.test(e.id) && /^Weekly challenge/.test(e.t)) out.push({ m: m, mi: mi, it: it, e: e });
        });
      });
    });
    return out;
  }
  function challengeCard(next) {
    var all = challenges();
    if (!all.length) return "";
    var pick = null;
    var full = function (m) {
      return m.items.every(function (i) {
        return PROGRESS.done && PROGRESS.done[i.id];
      });
    };
    all.forEach(function (c) {
      if (full(c.m) && !PROGRESS.ex[c.e.id]) pick = c;
    });
    if (!pick) return "";
    return (
      '<section class="panel t-ch"><p class="eyebrow">This week\'s challenge &middot; ' +
      esc(pick.m.t) +
      "</p><h2>" +
      esc(pick.e.t.replace(/^Weekly challenge: /, "")) +
      "</h2>" +
      '<p class="muted">One bigger exercise that mixes the whole chapter. Graded, with hints if you get stuck.</p>' +
      '<div class="row"><button class="btn" data-act="opench" data-id="' +
      esc(pick.it.id) +
      '" data-ex="' +
      esc(pick.e.id) +
      '">Open challenge</button></div></section>'
    );
  }
  document.addEventListener(
    "click",
    function (e) {
      var b = e.target.closest && e.target.closest('[data-act="opench"]');
      if (!b) return;
      e.preventDefault();
      e.stopPropagation();
      var eid = b.getAttribute("data-ex");
      openItem(b.getAttribute("data-id"));
      setTimeout(function () {
        var el = document.querySelector('input[data-act="ex"][data-id="' + eid + '"]');
        if (!el) return;
        for (var x = el.parentElement; x; x = x.parentElement)
          if (x.tagName === "DETAILS" && !x.open) x.open = true;
        setTimeout(function () {
          (el.closest("label") || el).scrollIntoView({ block: "start", behavior: "smooth" });
        }, 60);
      }, 250);
    },
    true,
  );

  function weakPanel() {
    var mk = mistakesData(),
      rows = [];
    TRACK1_MODULES.forEach(function (m) {
      var ans = 0,
        right = 0,
        fail = 0;
      m.items.forEach(function (i) {
        (CHECKS[i.id] || []).forEach(function (q, k) {
          var a = PROGRESS.qc[i.id + "|" + k];
          if (a != null) {
            ans++;
            if (a === q.answer) right++;
          }
        });
        var d = DEEP[i.id];
        if (d && d.examples)
          d.examples.forEach(function (x, k) {
            if (!x.check) return;
            var a = PROGRESS.qc[i.id + "|x" + k];
            if (a != null) {
              ans++;
              if (a === x.check.answer) right++;
            }
          });
      });
      mk.exs.forEach(function (x) {
        if (x.info.it.mod.id === m.id) fail++;
      });
      var acc = ans ? right / ans : 1;
      if ((ans >= 3 && acc < 0.8) || fail) rows.push({ m: m, ans: ans, acc: acc, fail: fail });
    });
    rows.sort(function (a, b) {
      return a.acc - a.fail * 0.1 - (b.acc - b.fail * 0.1);
    });
    var body = rows.length
      ? '<ul class="weak">' +
        rows
          .slice(0, 6)
          .map(function (r) {
            return (
              '<li><span class="wt">' +
              esc(r.m.n + " " + r.m.t) +
              '</span><span class="wm">' +
              (r.ans
                ? Math.round(r.acc * 100) + "% of " + r.ans + " quick checks right"
                : "No quick checks yet") +
              (r.fail
                ? " &middot; " + r.fail + " exercise" + (r.fail === 1 ? "" : "s") + " still failing"
                : "") +
              '</span><span class="wb"><i style="width:' +
              Math.round((1 - r.acc) * 100) +
              '%"></i></span><button class="btn small" data-act="openmod" data-id="' +
              r.m.id +
              '">Go back</button></li>'
            );
          })
          .join("") +
        "</ul>"
      : '<p class="note">Nothing stands out yet. Chapters show up here when under 80% of their quick checks are right, or an exercise is still failing.</p>';
    return '<section class="panel"><h2>Where you struggle</h2>' + body + "</section>";
  }

  function viewProgress() {
    var h = _dash();
    h = h.replace("<h1>Today</h1>", "<h1>Progress</h1>");
    h = h.replace(/<article class="panel next">[\s\S]*?<\/article>/, "");
    h = h.replace(/<section class="panel remp">[\s\S]*?<\/section>/, "");
    ["reviews", "fcpanel", "mkpanel"].forEach(function (id) {
      h = h.replace(new RegExp('<section class="panel" id="' + id + '">[\\s\\S]*?</section>'), "");
    });
    return h.replace(
      '<div class="cols"><div class="stack">',
      '<div class="cols"><div class="stack">' + weakPanel() + portfolioPanel(),
    );
  }

  function viewReview() {
    var t = today(),
      due = dueReviews(),
      rc = reviewCounts();
    var lessons = due.length
      ? '<ul class="revs">' +
        due
          .map(function (x) {
            var it = ITEMS.find(function (i) {
                return i.id === x.id;
              }),
              late = diffDays(t, x.r.due);
            return (
              "<li><div><b>" +
              esc(it.id + " " + it.t) +
              '</b><br><span class="muted">Rebuild &ldquo;' +
              esc(it.ex[0].t) +
              "&rdquo; from a blank file, then skim your notes.</span>" +
              (late > 0
                ? '<br><span class="late">' + late + (late === 1 ? " day" : " days") + " overdue</span>"
                : "") +
              '</div><div class="row">' +
              revStartBtn(it) +
              '<button class="btn small" data-act="review" data-id="' +
              esc(it.id) +
              '">Reviewed</button></div></li>'
            );
          })
          .join("") +
        "</ul>"
      : '<p class="note" style="margin-top:8px">No lessons to rebuild today.</p>';
    var sum =
      rc.cards + rc.lessons + rc.exercises
        ? "About " +
          Math.max(1, rc.min) +
          " min: flashcards first, then lessons to rebuild and exercises to redo."
        : "Nothing is due. You can still practise your flashcards.";
    return (
      '<div class="rv"><div><p class="eyebrow">' +
      esc(fmtDateLong(t)) +
      '</p><h1>Review</h1><p class="rv-sum">' +
      sum +
      "</p></div>" +
      fcPanel() +
      '<section class="panel" id="reviews"><h2>Lessons to rebuild</h2>' +
      lessons +
      "</section>" +
      xrPanel() +
      mistakesPanel() +
      "</div>"
    );
  }

  var _render = render;
  render = function () {
    var v = currentView();
    if (v === "review" || v === "progress") {
      var el = document.getElementById("view");
      el.innerHTML = v === "review" ? viewReview() : viewProgress();
      document.querySelectorAll("[data-tab]").forEach(function (a) {
        if (a.dataset.tab === v) a.setAttribute("aria-current", "page");
        else a.removeAttribute("aria-current");
      });
      highlight(el);
      return;
    }
    _render();
  };
  window.CALM = { weakPanel: weakPanel, viewReview: viewReview, viewProgress: viewProgress };
})();
/* ---------- wider search: worked examples and error explanations too ---------- */
(function () {
  var _build = buildIdx;
  buildIdx = function () {
    _build();
    ITEMS.forEach(function (i) {
      var d = DEEP[i.id];
      if (!d) return;
      var lesson = SEARCH_INDEX.find(function (r) {
        return r.k === "Lesson" && r.id === i.id;
      });
      if (lesson)
        lesson.txt +=
          " " + (d.how || []).join(" ").toLowerCase() + " " + (d.mistakes || []).join(" ").toLowerCase();
      (d.examples || []).forEach(function (x, k) {
        if (!x.title) return;
        SEARCH_INDEX.push({
          k: "Example",
          id: i.id + " ex" + (k + 1),
          lid: i.id,
          exTitle: x.title,
          t: x.title,
          sub: i.id + " " + i.t,
          tt: x.title.toLowerCase(),
          txt: ((x.code || "") + " " + (x.note || "")).toLowerCase(),
        });
      });
    });
    if (typeof ERRHELP !== "undefined" && ERRHELP.list)
      ERRHELP.list().forEach(function (r, n) {
        var t = String(r.t).replace(/\{\d\}/g, "…");
        var names = (
          String(r.re).match(/[A-Z][A-Za-z]*(Error|Exception|Warning)|E\d{4}|panicked|borrow/g) || []
        ).join(" ");
        SEARCH_INDEX.push({
          k: "Error",
          id: "",
          lid: r.l || "",
          eh: n,
          t: t,
          sub:
            (names ? names.split(" ")[0] + " · " : "") +
            (r.l ? "explained, with lesson " + r.l : "explained"),
          tt: (names + " " + t).toLowerCase(),
          txt: (String(r.re) + " " + r.m + " " + (r.f || []).join(" ")).toLowerCase(),
        });
      });
  };
  var _go = palGo;
  palGo = function () {
    var r = searchRows[searchSelected];
    if (!r) return;
    if (r.k === "Error") {
      palClose();
      ERRHELP.show(r.eh);
      return;
    }
    if (r.k === "Example") {
      palClose();
      openItem(r.lid);
      setTimeout(function () {
        var root = document.querySelector('details.item[data-item="' + r.lid + '"]');
        if (!root) return;
        var hit = [].find.call(root.querySelectorAll("p, h5, h4, b, strong, span"), function (e) {
          return e.textContent.trim() === r.exTitle;
        });
        if (hit) hit.scrollIntoView({ block: "start" });
      }, 260);
      return;
    }
    _go();
  };
  var _row = palRender;
  palRender = function () {
    _row();
    var q = document.getElementById("pal-q");
    if (q) q.placeholder = "Search lessons, examples, exercises and error messages";
    document.querySelectorAll("#pal-r li[data-k]").forEach(function (li) {
      var r = searchRows[+li.dataset.k];
      if (r && (r.k === "Error" || r.k === "Example")) {
        var b = li.querySelector(".pt2 b");
        if (b) b.textContent = r.t;
      }
    });
  };
})();
/* ---------- debugging practice: the same exercise, with one planted bug ---------- */
(function () {
  var DBG = {},
    PREV = {};
  function decorate(root) {
    (root || document).querySelectorAll(".ed[data-ed]").forEach(function (box) {
      var eid = box.dataset.ed,
        g = GRADE[eid];
      if (!g || !g.bug || box.querySelector(".dbg-btn")) return;
      var head = box.querySelector(".ed-h");
      if (!head) return;
      var b = document.createElement("button");
      b.type = "button";
      b.className = "linkbtn dbg-btn";
      b.dataset.act = "dbgon";
      b.dataset.id = eid;
      b.textContent = DBG[eid]
        ? "Back to my code"
        : PROGRESS.dbg && PROGRESS.dbg[eid]
          ? "Find the bug again ✓"
          : "Find the bug";
      if (DBG[eid]) b.dataset.act = "dbgoff";
      head.appendChild(b);
      if (DBG[eid] && !box.querySelector(".dbg-note")) box.insertBefore(note(eid), head.nextSibling);
    });
  }
  function note(eid) {
    var n = document.createElement("div");
    n.className = "dbg-note";
    n.setAttribute("role", "status");
    n.innerHTML =
      '<b>Debugging practice.</b> This version of the answer has one bug. Submit it to see which tests fail, read what they expected, then fix the code. <button type="button" class="linkbtn" data-act="dbgline" data-id="' +
      eid +
      '">Show me the line</button>';
    return n;
  }
  function setCode(eid, code) {
    var ta = document.getElementById("ed-" + eid);
    if (!ta) return;
    ta.value = code;
    CODE[eid] = code;
    if (typeof codeSave === "function") codeSave(eid, code);
    ta.dispatchEvent(new Event("input", { bubbles: true }));
  }
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest('[data-act^="dbg"]');
    if (!b) return;
    var eid = b.dataset.id,
      g = GRADE[eid],
      a = b.dataset.act;
    if (!g) return;
    var ta = document.getElementById("ed-" + eid);
    if (a === "dbgon") {
      PREV[eid] = ta ? ta.value : CODE[eid] || "";
      DBG[eid] = 1;
      setCode(eid, g.bug);
      var box = b.closest(".ed");
      if (box && !box.querySelector(".dbg-note"))
        box.insertBefore(note(eid), box.querySelector(".ed-h").nextSibling);
      b.dataset.act = "dbgoff";
      b.textContent = "Back to my code";
      toast("Bug planted. Submit to see which tests fail.");
    } else if (a === "dbgoff") {
      delete DBG[eid];
      setCode(eid, PREV[eid] != null ? PREV[eid] : g.starter || "");
      var bx = b.closest(".ed"),
        nt = bx && bx.querySelector(".dbg-note");
      if (nt) nt.remove();
      b.dataset.act = "dbgon";
      b.textContent = PROGRESS.dbg && PROGRESS.dbg[eid] ? "Find the bug again ✓" : "Find the bug";
    } else if (a === "dbgline" && ta) {
      var lines = ta.value.split("\n"),
        ln = Math.max(1, Math.min(lines.length, g.bugLine || 1)),
        start = 0;
      for (var i = 0; i < ln - 1; i++) start += lines[i].length + 1;
      ta.focus();
      ta.setSelectionRange(start, start + lines[ln - 1].length);
      b.textContent = "It's line " + ln;
    }
  });
  var _run = doRun;
  doRun = function (eid, mode) {
    var p = _run(eid, mode);
    if (DBG[eid] && mode === "check")
      Promise.resolve(p).then(function () {
        var a = PROGRESS.auto && PROGRESS.auto[eid];
        if (a && a.t && a.p === a.t) {
          PROGRESS.dbg = PROGRESS.dbg || {};
          PROGRESS.dbg[eid] = today();
          delete DBG[eid];
          save();
          toast("Bug found and fixed. That is real debugging.");
          var bx = document.querySelector('.ed[data-ed="' + eid + '"]'),
            nt = bx && bx.querySelector(".dbg-note");
          if (nt) nt.remove();
          var bt = bx && bx.querySelector(".dbg-btn");
          if (bt) {
            bt.dataset.act = "dbgon";
            bt.textContent = "Find the bug again ✓";
          }
        }
      });
    return p;
  };
  var _hl = highlight;
  highlight = function (root) {
    _hl(root);
    decorate(root);
  };
})();
