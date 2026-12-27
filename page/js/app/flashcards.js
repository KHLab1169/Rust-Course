/* Flashcards and mistakes: quick-check questions from finished lessons come back as
   flashcards on a spaced schedule (FC_INT, in days), and so do module quiz questions the learner
   missed (PROGRESS.qm). The mistakes panel lists exercises whose last attempt failed, and
   quick checks and quiz questions that are still wrong. Part of the app's
   shared scope: course.json sets the order. */
/* LEARN:BEGIN */
var FC_INT = [1, 3, 7, 14, 30, 60],
  flashcardSession = null;
function fcAll() {
  var out = [];
  ITEMS.forEach(function (i) {
    if (!PROGRESS.done[i.id]) return;
    (CHECKS[i.id] || []).forEach(function (q, k) {
      out.push({
        key: i.id + "|" + k,
        it: i,
        q: q.q,
        code: q.code || "",
        options: q.options,
        answer: q.answer,
        explain: q.explain,
        md: false,
      });
    });
    var d = DEEP[i.id];
    if (d && d.examples)
      d.examples.forEach(function (x, k) {
        var c = x.check;
        if (!c) return;
        out.push({
          key: i.id + "|x" + k,
          it: i,
          q: c.q,
          code: x.code || "",
          options: c.options,
          answer: c.answer,
          explain: c.explain,
          md: true,
        });
      });
  });
  return out.concat(fcQuizCards());
}
// The quiz questions missed so far, as cards. A question that is no longer in the course is left out.
function fcQuizCards() {
  var missed = PROGRESS.qm || {},
    out = [];
  if (!Object.keys(missed).length) return out;
  TRACK1_MODULES.forEach(function (m) {
    (QUIZ[m.id] || []).forEach(function (q) {
      if (q.pool !== "quiz" || !missed[q.id]) return;
      out.push({
        key: "quiz|" + q.id,
        mod: m,
        since: missed[q.id],
        q: q.prompt,
        code: q.code || "",
        options: q.options,
        answer: q.answer[0],
        all: q.answer, // every right option: some questions have more than one
        multi: q.type === "multi",
        explain: q.explain || "",
        md: false,
        plain: true,
      });
    });
  });
  return out;
}
// Called with a quiz's questions and score when it is submitted. Returns how many were missed.
function rememberMissed(questions, result) {
  var missed = (PROGRESS.qm = PROGRESS.qm || {}),
    n = 0;
  questions.forEach(function (q, k) {
    if (result.per[k]) return;
    n++;
    missed[q.id] = today();
    // Missed again: a card that was already learned starts over.
    if (PROGRESS.fc) delete PROGRESS.fc["quiz|" + q.id];
  });
  return n;
}
function fcRight(c, picked) {
  if (!c.multi) return picked === c.answer;
  return picked.slice().sort().join() === c.all.slice().sort().join();
}
function fcState(c) {
  PROGRESS.fc = PROGRESS.fc || {};
  var f = PROGRESS.fc[c.key];
  if (f) return f;
  // The quiz has just shown the answer, so the first time is the day after.
  if (c.mod) return { box: 0, due: addDays(c.since, FC_INT[0]), implicit: 1 };
  var ch = PROGRESS.qc[c.key],
    t = today();
  if (ch != null && ch !== c.answer) return { box: 0, due: t, implicit: 1 };
  if (ch == null) return { box: 0, due: t, implicit: 1 };
  var base = PROGRESS.done[c.it.id] || t;
  return { box: 1, due: addDays(base, FC_INT[1]), implicit: 1 };
}
function fcDue() {
  var t = today();
  return fcAll().filter(function (c) {
    return fcState(c).due <= t;
  });
}
function fcPanel() {
  var all = fcAll(),
    t = today();
  if (!all.length)
    return '<section class="panel" id="fcpanel"><h2>Flashcards</h2><p class="note">Finish a lesson and its quick checks become flashcards here, brought back on a spaced schedule (1, 3, 7, 14, 30 and 60 days). Quiz questions you miss join them.</p></section>';
  var due = all.filter(function (c) {
      return fcState(c).due <= t;
    }),
    boxes = [0, 0, 0, 0, 0, 0];
  all.forEach(function (c) {
    boxes[Math.min(5, fcState(c).box)]++;
  });
  var mx = Math.max.apply(null, boxes) || 1;
  var bx =
    '<div class="fc-boxes" role="img" aria-label="Cards per box: ' +
    boxes.join(", ") +
    '">' +
    boxes
      .map(function (n, k) {
        return (
          '<span><i style="height:' +
          Math.max(3, Math.round((n / mx) * 26)) +
          'px"></i>' +
          (k === 5 ? "60d" : FC_INT[k] + "d") +
          " <em>" +
          n +
          "</em></span>"
        );
      })
      .join("") +
    "</div>";
  var body;
  if (flashcardSession && flashcardSession.q.length) {
    body = fcCard();
  } else if (flashcardSession && flashcardSession.fin) {
    body =
      '<div class="fc-done" role="status">Session done: ' +
      flashcardSession.right +
      " of " +
      flashcardSession.seen +
      " right. Cards you missed come back tomorrow.</div>";
  } else body = "";
  return (
    '<section class="panel" id="fcpanel"><h2>Flashcards</h2><div class="fc-top"><span class="n">' +
    due.length +
    '</span><span class="s">' +
    (due.length
      ? "card" + (due.length === 1 ? "" : "s") + " due today, from " + all.length + " in your deck."
      : "Nothing due. " + all.length + " card" + (all.length === 1 ? "" : "s") + " in your deck.") +
    "</span>" +
    (flashcardSession && flashcardSession.q.length
      ? ""
      : '<button type="button" class="btn' +
        (due.length ? " primary" : "") +
        '" data-act="fcstart"' +
        (due.length ? "" : ' data-v="all"') +
        ">" +
        (due.length ? "Review " + Math.min(due.length, 20) + " now" : "Practise anyway") +
        "</button>") +
    "</div>" +
    bx +
    body +
    "</section>"
  );
}
function fcCard() {
  var c = flashcardSession.q[0],
    ch = flashcardSession.pick,
    done = ch != null,
    f = fcState(c),
    answers = c.all || [c.answer],
    chosen = c.multi ? (done ? ch : flashcardSession.sel) : [ch],
    ok = done && fcRight(c, ch);
  var opts = c.options
    .map(function (o, n) {
      var on = chosen.indexOf(n) >= 0,
        cls = done ? (answers.indexOf(n) >= 0 ? " right" : on ? " wrong" : "") : "";
      return (
        '<button type="button" class="qcopt' +
        (c.md ? " dxopt" : "") +
        cls +
        '" data-act="' +
        (c.multi ? "fctoggle" : "fcpick") +
        '" data-n="' +
        n +
        '"' +
        (c.multi ? ' aria-pressed="' + on + '"' : "") +
        (done ? " disabled" : "") +
        ">" +
        (c.md ? inlineMarkdown(o) : c.plain ? "<span>" + esc(o) + "</span>" : "<code>" + esc(o) + "</code>") +
        "</button>"
      );
    })
    .join("");
  return (
    '<div class="fc-card" aria-live="polite"><div class="meta"><span>Card ' +
    (flashcardSession.seen + 1) +
    " of " +
    (flashcardSession.seen + flashcardSession.q.length) +
    " &middot; box " +
    (f.box + 1) +
    '</span><button type="button" data-act="' +
    (c.mod ? "openquiz" : "open") +
    '" data-id="' +
    esc(c.mod ? c.mod.id : c.it.id) +
    '">' +
    esc(c.mod ? "Quiz: " + c.mod.t : c.it.id + " " + c.it.t) +
    "</button></div>" +
    '<p class="q">' +
    (c.md ? inlineMarkdown(c.q) : esc(c.q)) +
    (c.multi ? ' <span class="note">(select all that apply)</span>' : "") +
    "</p>" +
    (c.code ? "<pre><code>" + esc(c.code) + "</code></pre>" : "") +
    '<div class="qcopts">' +
    opts +
    "</div>" +
    (done
      ? '<p class="qcx ' +
        (ok ? "ok" : "no") +
        '"><b>' +
        (ok ? "Right." : "Not quite.") +
        "</b> " +
        (c.md ? inlineMarkdown(c.explain) : esc(c.explain)) +
        "</p>"
      : "") +
    '<div class="fc-act">' +
    (done
      ? '<button type="button" class="btn primary" data-act="fcnext">' +
        (flashcardSession.q.length > 1 ? "Next card" : "Finish") +
        "</button>"
      : c.multi
        ? '<button type="button" class="btn primary" data-act="fcpick"' +
          (chosen.length ? "" : " disabled") +
          ">Check answer</button>"
        : "") +
    '<button type="button" class="btn" data-act="fcstop">End session</button></div></div>'
  );
}
function fcRefresh(focusSel) {
  var el = document.getElementById("fcpanel");
  if (!el) return;
  var w = document.createElement("div");
  w.innerHTML = fcPanel();
  el.replaceWith(w.firstChild);
  var mk = document.getElementById("mkpanel");
  if (mk) {
    var w2 = document.createElement("div");
    w2.innerHTML = mistakesPanel();
    mk.replaceWith(w2.firstChild);
  }
  if (focusSel) {
    var f = document.querySelector("#fcpanel " + focusSel);
    if (f) f.focus({ preventScroll: true });
  }
}
function mistakesData() {
  var last = {},
    cnt = {};
  (PROGRESS.alog || []).forEach(function (a) {
    if (a[2] < a[3]) {
      last[a[1]] = a;
      cnt[a[1]] = (cnt[a[1]] || 0) + 1;
    } else {
      delete last[a[1]];
    }
  });
  var exs = Object.keys(last)
    .filter(function (eid) {
      return !PROGRESS.ex[eid] && exInfo(eid);
    })
    .map(function (eid) {
      var a = last[eid];
      return { eid: eid, info: exInfo(eid), date: a[0], p: a[2], n: a[3], name: a[4], cnt: cnt[eid] };
    })
    .sort(function (x, y) {
      return x.date < y.date ? 1 : x.date > y.date ? -1 : 0;
    });
  PROGRESS.fc = PROGRESS.fc || {};
  var qs = [];
  ITEMS.forEach(function (i) {
    (CHECKS[i.id] || []).forEach(function (q, k) {
      var key = i.id + "|" + k,
        ch = PROGRESS.qc[key];
      if (ch != null && ch !== q.answer && !((PROGRESS.fc[key] || {}).box >= 2))
        qs.push({ key: key, it: i, q: q.q, yours: q.options[ch], right: q.options[q.answer] });
    });
    var d = DEEP[i.id];
    if (d && d.examples)
      d.examples.forEach(function (x, k) {
        var c = x.check,
          key = i.id + "|x" + k;
        if (!c) return;
        var ch = PROGRESS.qc[key];
        if (ch != null && ch !== c.answer && !((PROGRESS.fc[key] || {}).box >= 2))
          qs.push({ key: key, it: i, q: c.q, yours: c.options[ch], right: c.options[c.answer] });
      });
  });
  var quiz = fcQuizCards().filter(function (c) {
    return !((PROGRESS.fc[c.key] || {}).box >= 2);
  });
  return { exs: exs, qs: qs, quiz: quiz };
}
function mkStrip(s) {
  return String(s || "").replace(/[`*_]/g, "");
}
function mistakesPanel() {
  var m = mistakesData();
  if (!m.exs.length && !m.qs.length && !m.quiz.length)
    return '<section class="panel" id="mkpanel"><h2>Mistakes notebook</h2><p class="note">Exercises you have not passed yet, and quick checks and quiz questions you got wrong, collect here, so you can go back to them. Nothing here right now.</p></section>';
  function exRow(x) {
    return (
      '<li><span class="ic" aria-hidden="true">✗</span><span class="tx"><b>' +
      esc(x.info.e.t) +
      "</b><small>" +
      x.p +
      "/" +
      x.n +
      " tests passed" +
      (x.name ? " &middot; failing: <code>" + esc(x.name) + "</code>" : "") +
      " &middot; " +
      x.cnt +
      " failed run" +
      (x.cnt === 1 ? "" : "s") +
      '</small></span><button type="button" class="btn" data-act="open" data-id="' +
      esc(x.info.it.id) +
      '" aria-label="Open ' +
      esc(x.info.it.id) +
      " to retry " +
      esc(x.info.e.t) +
      '">Retry</button></li>'
    );
  }
  function qRow(x) {
    return (
      '<li><span class="ic q" aria-hidden="true">?</span><span class="tx"><b>' +
      esc(mkStrip(x.q)) +
      "</b><small>You said <code>" +
      esc(mkStrip(x.yours)) +
      "</code> &middot; answer <code>" +
      esc(mkStrip(x.right)) +
      '</code></small></span><button type="button" class="btn" data-act="open" data-id="' +
      esc(x.it.id) +
      '" aria-label="Open lesson ' +
      esc(x.it.id) +
      '">' +
      esc(x.it.id) +
      "</button></li>"
    );
  }
  function quizRow(c) {
    return (
      '<li><span class="ic q" aria-hidden="true">?</span><span class="tx"><b>' +
      esc(c.q) +
      "</b><small>" +
      esc(c.mod.t) +
      '</small></span><button type="button" class="btn" data-act="openquiz" data-id="' +
      esc(c.mod.id) +
      '" aria-label="Open the quiz: ' +
      esc(c.mod.t) +
      '">Quiz</button></li>'
    );
  }
  function list(arr, fn, cap) {
    var a = arr.slice(0, cap).map(fn).join(""),
      b = arr.slice(cap).map(fn).join("");
    return (
      '<ul class="mk-list">' +
      a +
      "</ul>" +
      (b
        ? '<details class="mk-more"><summary>Show ' +
          (arr.length - cap) +
          ' more</summary><ul class="mk-list">' +
          b +
          "</ul></details>"
        : "")
    );
  }
  return (
    '<section class="panel" id="mkpanel"><h2>Mistakes notebook</h2><p class="note">What you have not got right yet. Exercises leave when they pass; quick checks and quiz questions leave once you get them right twice in flashcards.</p>' +
    (m.exs.length
      ? '<p class="mk-h">Exercises still failing (' + m.exs.length + ")</p>" + list(m.exs, exRow, 4)
      : "") +
    (m.qs.length
      ? '<p class="mk-h">Quick checks missed (' + m.qs.length + ")</p>" + list(m.qs, qRow, 4)
      : "") +
    (m.quiz.length
      ? '<p class="mk-h">Quiz questions missed (' + m.quiz.length + ")</p>" + list(m.quiz, quizRow, 4)
      : "") +
    "</section>"
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act^="fc"]');
  if (!b) return;
  var a = b.dataset.act,
    t = today();
  PROGRESS.fc = PROGRESS.fc || {};
  if (a === "fcstart") {
    var pool =
      b.dataset.v === "all"
        ? fcAll().sort(function (x, y) {
            return fcState(x).due < fcState(y).due ? -1 : 1;
          })
        : fcDue();
    pool = pool
      .sort(function () {
        return Math.random() - 0.5;
      })
      .slice(0, 20);
    flashcardSession = { q: pool, pick: null, sel: [], seen: 0, right: 0 };
    fcRefresh(".qcopt");
  } else if (a === "fctoggle" && flashcardSession && flashcardSession.pick == null) {
    var option = +b.dataset.n,
      at = flashcardSession.sel.indexOf(option);
    if (at < 0) flashcardSession.sel.push(option);
    else flashcardSession.sel.splice(at, 1);
    fcRefresh('[data-act="fctoggle"][data-n="' + option + '"]');
  } else if (
    a === "fcpick" &&
    flashcardSession &&
    flashcardSession.q.length &&
    flashcardSession.pick == null
  ) {
    var c = flashcardSession.q[0],
      n = c.multi ? flashcardSession.sel.slice() : +b.dataset.n,
      f = fcState(c),
      ok = fcRight(c, n);
    flashcardSession.pick = n;
    var box = ok ? Math.min(5, f.box + 1) : 0;
    PROGRESS.fc[c.key] = { box: box, due: addDays(t, ok ? FC_INT[box] : 1), last: t };
    if (ok) flashcardSession.right++;
    if (!c.mod && PROGRESS.qc[c.key] == null) PROGRESS.qc[c.key] = n;
    countActivity(1);
    save();
    fcRefresh('[data-act="fcnext"]');
  } else if (a === "fcnext" && flashcardSession) {
    flashcardSession.q.shift();
    flashcardSession.seen++;
    flashcardSession.pick = null;
    flashcardSession.sel = [];
    if (!flashcardSession.q.length) flashcardSession.fin = 1;
    fcRefresh(flashcardSession.q.length ? ".qcopt" : null);
  } else if (a === "fcstop") {
    flashcardSession = null;
    fcRefresh('[data-act="fcstart"]');
  }
});
/* LEARN:END */
